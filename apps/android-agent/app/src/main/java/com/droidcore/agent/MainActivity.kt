package com.droidcore.agent

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import com.droidcore.agent.ui.DashboardScreen
import com.droidcore.agent.ui.PairingScreen

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        KeystoreHelper.ensureKey()
        setContent {
            MaterialTheme {
                Surface {
                    val screen = remember { mutableStateOf("dashboard") }
                    when (screen.value) {
                        "pairing" -> PairingScreen()
                        else -> DashboardScreen()
                    }
                }
            }
        }
    }
}
