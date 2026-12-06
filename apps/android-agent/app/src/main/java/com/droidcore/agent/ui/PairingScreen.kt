package com.droidcore.agent.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable

@Composable
fun PairingScreen() {
    Column {
        Text("Pairing")
        Text("Generate device identity key in Keystore")
        Button(onClick = {}) { Text("Generate Key") }
        Text("QR payload and manual fallback to be implemented")
    }
}
