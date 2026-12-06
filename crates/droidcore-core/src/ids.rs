//! Shared identifier newtypes.

use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! id_type {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Self {
                Self(value.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self(value)
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                Self(value.to_string())
            }
        }
    };
}

id_type!(DeviceId, "Identifier for a connected Android device.");
id_type!(
    PackageId,
    "Identifier for an Android package (application id)."
);
id_type!(TaskId, "Identifier for a scheduled task.");
id_type!(
    OperationId,
    "Identifier for a single file/device operation."
);
id_type!(AgentSessionId, "Identifier for a desktop-agent session.");
id_type!(UserId, "Identifier for an Android user/profile.");
