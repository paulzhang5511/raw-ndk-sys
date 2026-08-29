package com.raw.ndk.demo

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.navigation.NavController
import com.raw.ndk.demo.bridge.NativeBridge
import com.raw.ndk.demo.model.scenarios
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ScenarioDetailScreen(scenarioId: String) {
    val scenario = scenarios.find { it.id == scenarioId } ?: return
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    var result by remember { mutableStateOf("Press Run to execute...") }
    var running by remember { mutableStateOf(false) }

    Scaffold(
        topBar = { TopAppBar(title = { Text(scenario.title) }) },
        modifier = Modifier.fillMaxSize(),
    ) { innerPadding ->
        Column(
            modifier = Modifier.fillMaxSize().padding(innerPadding).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(scenario.description, style = MaterialTheme.typography.bodyMedium)
            Text("NDK API: ${scenario.ndkApi}", style = MaterialTheme.typography.labelMedium)
            Text("Library: ${scenario.linkedLib}", style = MaterialTheme.typography.labelMedium)
            HorizontalDivider()
            Button(
                onClick = {
                    running = true
                    result = "Running..."
                    scope.launch {
                        result = withContext(if (scenario.id == "sc06-choreographer") Dispatchers.Main else Dispatchers.IO) {
                            runScenario(scenario.id, context)
                        }
                        running = false
                    }
                },
                enabled = !running,
            ) { Text(if (running) "Running..." else "Run") }
            Text("Result:", style = MaterialTheme.typography.titleSmall)
            Card(modifier = Modifier.fillMaxWidth()) {
                Text(
                    text = result,
                    modifier = Modifier.padding(12.dp),
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }
    }
}

private fun runScenario(id: String, context: android.content.Context): String {
    return try {
        when (id) {
            "sc01-log" -> {
                val ret = NativeBridge.sc01Log("raw-ndk-demo", "Hello from Rust NDK!")
                "__android_log_write returned: $ret (check logcat)"
            }
            "sc02-bitmap" -> {
                val bitmap = android.graphics.Bitmap.createBitmap(100, 100, android.graphics.Bitmap.Config.ARGB_8888)
                NativeBridge.sc02BitmapInfo(bitmap)
            }
            "sc03-asset" -> {
                NativeBridge.sc03ReadAsset(context.assets, "test.txt")
            }
            "sc04-sensor" -> NativeBridge.sc04ReadAccelerometer()
            "sc05-looper" -> NativeBridge.sc05TestLooper()
            "sc06-choreographer" -> NativeBridge.sc06PostFrameCallback()
            "sc07-trace" -> NativeBridge.sc07TraceSection()
            "sc08-hwbuffer" -> NativeBridge.sc08AllocateHwBuffer()
            "sc09-imagedecoder" -> {
                val bytes = context.assets.open("test.png").use { it.readBytes() }
                NativeBridge.sc09DecodeImage(bytes)
            }
            "sc10-permission" -> {
                val pid = android.os.Process.myPid()
                val uid = android.os.Process.myUid()
                NativeBridge.sc10CheckPermission("android.permission.CAMERA", pid, uid)
            }
            else -> "Unknown scenario: $id"
        }
    } catch (e: Exception) {
        "Error: ${e.message}"
    }
}
