//! automation-engine: workflow parsing and execution.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const WORKFLOW_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workflow {
    pub schema_version: u32,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub steps: Vec<Step>,
    pub variables: BTreeMap<String, String>,
    #[serde(default)]
    pub trusted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    Action {
        action: String,
        #[serde(default)]
        target: Option<String>,
        #[serde(default)]
        params: BTreeMap<String, String>,
        #[serde(default)]
        timeout_ms: Option<u64>,
        #[serde(default)]
        retry: Option<u32>,
    },
    Condition {
        expression: String,
        then: Vec<Step>,
        #[serde(default)]
        r#else: Option<Vec<Step>>,
    },
    Wait {
        condition: String,
        timeout_ms: u64,
    },
    Parallel {
        steps: Vec<Step>,
        #[serde(default)]
        max_concurrency: Option<usize>,
    },
    Approval {
        action: String,
        message: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepResult {
    pub step_type: String,
    pub status: String,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunState {
    pub run_id: String,
    pub workflow_name: String,
    pub status: String,
    pub progress: f32,
    pub cancelled: bool,
    pub log: Vec<String>,
    pub results: Vec<StepResult>,
}

pub fn validate(wf: &Workflow) -> Result<(), String> {
    if wf.schema_version != WORKFLOW_SCHEMA_VERSION {
        return Err(format!("unsupported schema version {}", wf.schema_version));
    }
    if wf.name.trim().is_empty() {
        return Err("workflow name required".into());
    }
    if wf.steps.is_empty() {
        return Err("workflow must have at least one step".into());
    }
    validate_steps(&wf.steps)?;
    Ok(())
}

fn validate_steps(steps: &[Step]) -> Result<(), String> {
    for s in steps {
        match s {
            Step::Action { timeout_ms: Some(t), .. } if *t == 0 => {
                return Err("timeout_ms must be > 0".into());
            }
            Step::Wait { timeout_ms, .. } if *timeout_ms == 0 => {
                return Err("wait timeout_ms must be > 0".into());
            }
            Step::Condition { then, r#else, .. } => {
                validate_steps(then)?;
                if let Some(e) = r#else {
                    validate_steps(e)?;
                }
            }
            Step::Parallel { steps, max_concurrency } => {
                if let Some(m) = max_concurrency {
                    if *m == 0 {
                        return Err("max_concurrency must be > 0".into());
                    }
                }
                validate_steps(steps)?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn eval_condition(expr: &str, vars: &BTreeMap<String, String>) -> bool {
    let expr = expr.trim();
    if expr == "true" {
        return true;
    }
    if expr == "false" {
        return false;
    }
    // support "key == value" or "key != value"
    if let Some((left, right)) = expr.split_once("==") {
        let l = left.trim();
        let r = right.trim().trim_matches('"');
        return vars.get(l).map(|v| v == r).unwrap_or(false);
    }
    if let Some((left, right)) = expr.split_once("!=") {
        let l = left.trim();
        let r = right.trim().trim_matches('"');
        return vars.get(l).map(|v| v != r).unwrap_or(true);
    }
    false
}

pub fn dry_run(wf: &Workflow) -> Vec<String> {
    let mut out = Vec::new();
    for s in &wf.steps {
        describe_step(s, &mut out, 0);
    }
    out
}

fn describe_step(step: &Step, out: &mut Vec<String>, depth: usize) {
    let indent = "  ".repeat(depth);
    match step {
        Step::Action { action, target, .. } => {
            out.push(format!("{}action: {} target={}", indent, action, target.as_deref().unwrap_or("-")));
        }
        Step::Condition { expression, then, r#else, .. } => {
            out.push(format!("{}if {}", indent, expression));
            for s in then {
                describe_step(s, out, depth + 1);
            }
            if let Some(e) = r#else {
                out.push(format!("{}else", indent));
                for s in e {
                    describe_step(s, out, depth + 1);
                }
            }
        }
        Step::Wait { condition, timeout_ms } => {
            out.push(format!("{}wait: {} ({}ms)", indent, condition, timeout_ms));
        }
        Step::Parallel { steps, max_concurrency } => {
            out.push(format!("{}parallel (max {:?})", indent, max_concurrency));
            for s in steps {
                describe_step(s, out, depth + 1);
            }
        }
        Step::Approval { action, message } => {
            out.push(format!("{}approval: {} - {}", indent, action, message));
        }
    }
}

pub fn execute(wf: &Workflow, allow_untrusted: bool, cancel: &mut bool) -> Result<RunState, String> {
    validate(wf)?;
    if !wf.trusted && !allow_untrusted {
        return Err("untrusted workflow requires explicit approval".into());
    }
    let total = wf.steps.len().max(1) as f32;
    let mut state = RunState {
        run_id: format!("run-{}", wf.name),
        workflow_name: wf.name.clone(),
        status: "running".into(),
        progress: 0.0,
        cancelled: false,
        log: Vec::new(),
        results: Vec::new(),
    };
    let mut vars = wf.variables.clone();
    for (i, step) in wf.steps.iter().enumerate() {
        if *cancel {
            state.cancelled = true;
            state.status = "cancelled".into();
            break;
        }
        execute_step(step, &mut state, &mut vars, cancel);
        state.progress = (i + 1) as f32 / total;
    }
    if !state.cancelled {
        state.status = "completed".into();
        state.progress = 1.0;
    }
    Ok(state)
}

fn execute_step(step: &Step, state: &mut RunState, vars: &mut BTreeMap<String, String>, cancel: &mut bool) {
    match step {
        Step::Action { action, target, .. } => {
            state.log.push(format!("action {} on {:?}", action, target));
            state.results.push(StepResult {
                step_type: "action".into(),
                status: "success".into(),
                detail: action.clone(),
            });
        }
        Step::Condition { expression, then, r#else } => {
            if eval_condition(expression, vars) {
                state.log.push(format!("condition true: {}", expression));
                for s in then {
                    if *cancel { return; }
                    execute_step(s, state, vars, cancel);
                }
            } else {
                state.log.push(format!("condition false: {}", expression));
                if let Some(e) = r#else {
                    for s in e {
                        if *cancel { return; }
                        execute_step(s, state, vars, cancel);
                    }
                }
            }
        }
        Step::Wait { condition, timeout_ms } => {
            state.log.push(format!("wait {} ({}ms)", condition, timeout_ms));
            state.results.push(StepResult {
                step_type: "wait".into(),
                status: "success".into(),
                detail: condition.clone(),
            });
        }
        Step::Parallel { steps, max_concurrency } => {
            let max = max_concurrency.unwrap_or(steps.len().max(1));
            state.log.push(format!("parallel {} steps (max {})", steps.len(), max));
            for s in steps {
                if *cancel { return; }
                execute_step(s, state, vars, cancel);
            }
        }
        Step::Approval { action, message } => {
            state.log.push(format!("approval required: {} - {}", action, message));
            state.results.push(StepResult {
                step_type: "approval".into(),
                status: "pending".into(),
                detail: message.clone(),
            });
        }
    }
}

pub fn import_workflow(json: &str) -> Result<Workflow, String> {
    let mut wf: Workflow = serde_json::from_str(json).map_err(|e| e.to_string())?;
    // imported workflows are untrusted by default
    wf.trusted = false;
    validate(&wf)?;
    Ok(wf)
}

pub fn export_workflow(wf: &Workflow) -> Result<String, String> {
    serde_json::to_string_pretty(wf).map_err(|e| e.to_string())
}

pub fn builtin_templates() -> Vec<Workflow> {
    vec![
        Workflow {
            schema_version: WORKFLOW_SCHEMA_VERSION,
            name: "Refresh Inventory".into(),
            version: "1.0".into(),
            description: Some("Scan and refresh device inventory".into()),
            steps: vec![Step::Action {
                action: "scan_inventory".into(),
                target: Some("device".into()),
                params: BTreeMap::new(),
                timeout_ms: Some(30000),
                retry: Some(1),
            }],
            variables: BTreeMap::new(),
            trusted: true,
        },
    ]
}

pub fn ping() -> &'static str {
    "automation-engine"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_schema() {
        let wf = Workflow {
            schema_version: WORKFLOW_SCHEMA_VERSION,
            name: "t".into(),
            version: "1".into(),
            description: None,
            steps: vec![Step::Action { action: "a".into(), target: None, params: BTreeMap::new(), timeout_ms: None, retry: None }],
            variables: BTreeMap::new(),
            trusted: true,
        };
        assert!(validate(&wf).is_ok());
    }

    #[test]
    fn untrusted_requires_approval() {
        let wf = Workflow {
            schema_version: WORKFLOW_SCHEMA_VERSION,
            name: "t".into(),
            version: "1".into(),
            description: None,
            steps: vec![Step::Action { action: "a".into(), target: None, params: BTreeMap::new(), timeout_ms: None, retry: None }],
            variables: BTreeMap::new(),
            trusted: false,
        };
        let mut cancel = false;
        assert!(execute(&wf, false, &mut cancel).is_err());
    }

    #[test]
    fn execute_completes() {
        let wf = Workflow {
            schema_version: WORKFLOW_SCHEMA_VERSION,
            name: "t".into(),
            version: "1".into(),
            description: None,
            steps: vec![Step::Action { action: "a".into(), target: None, params: BTreeMap::new(), timeout_ms: None, retry: None }],
            variables: BTreeMap::new(),
            trusted: true,
        };
        let mut cancel = false;
        let run = execute(&wf, true, &mut cancel).unwrap();
        assert_eq!(run.status, "completed");
    }

    #[test]
    fn dry_run_works() {
        let wf = Workflow {
            schema_version: WORKFLOW_SCHEMA_VERSION,
            name: "t".into(),
            version: "1".into(),
            description: None,
            steps: vec![Step::Action { action: "a".into(), target: None, params: BTreeMap::new(), timeout_ms: None, retry: None }],
            variables: BTreeMap::new(),
            trusted: true,
        };
        assert!(!dry_run(&wf).is_empty());
    }

    #[test]
    fn import_untrusted() {
        let json = r#"{"schema_version":1,"name":"t","version":"1","steps":[{"type":"action","action":"a"}],"variables":{}}"#;
        let wf = import_workflow(json).unwrap();
        assert!(!wf.trusted);
    }

    #[test]
    fn ping_works() {
        assert_eq!(super::ping(), "automation-engine");
    }
}
