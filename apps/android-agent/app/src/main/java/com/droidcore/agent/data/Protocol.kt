package com.droidcore.agent.data

data class Capability(val name: String, val version: String, val available: Boolean)

data class DeviceInfo(val manufacturer: String, val model: String, val androidVersion: String, val sdkLevel: Int)

data class AgentStatus(val version: String, val accessMode: String, val capabilities: List<Capability>)

data class AppInventoryItem(val packageName: String, val version: String, val enabled: Boolean)

data class OperationRequest(
    val id: String,
    val idempotencyKey: String,
    val operation: String,
    val target: String,
    val params: Map<String, String> = emptyMap(),
    val timeoutMs: Long = 30000
)

data class OperationResult(val id: String, val success: Boolean, val code: String, val message: String)

data class ProtoError(val code: String, val message: String, val retryable: Boolean)
