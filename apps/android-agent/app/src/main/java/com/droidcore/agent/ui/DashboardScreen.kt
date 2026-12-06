package com.droidcore.agent.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable

@Composable
fun DashboardScreen() {
    Column {
        Text("Agent Dashboard")
        Text("Version: 0.1.0")
        Text("Android version: (device)")
        Text("Device model: (device)")
        Text("Pairing status: not paired")
        Text("Access mode: standard")
        Text("Granted permissions: (list)")
        Text("Active services: (list)")
        Text("Recent events: (list)")
        Text("Health diagnostics: OK")
    }
}
