package com.raw.ndk.demo

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import com.raw.ndk.demo.model.scenarios
import com.raw.ndk.demo.ui.theme.RawSdkSysDemoTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            RawSdkSysDemoTheme {
                val navController = rememberNavController()
                NavHost(navController = navController, startDestination = "scenarios") {
                    composable("scenarios") {
                        ScenarioListScreen(onItemClick = { id ->
                            navController.navigate("scenario/$id")
                        })
                    }
                    composable("scenario/{id}") { backStackEntry ->
                        val id = backStackEntry.arguments?.getString("id") ?: ""
                        ScenarioDetailScreen(scenarioId = id)
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ScenarioListScreen(onItemClick: (String) -> Unit) {
    Scaffold(
        topBar = { TopAppBar(title = { Text("raw-ndk-sys Demo") }) },
        modifier = Modifier.fillMaxSize(),
    ) { innerPadding ->
        LazyColumn(
            modifier = Modifier.fillMaxSize().padding(innerPadding),
            contentPadding = PaddingValues(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            items(scenarios) { scenario ->
                Card(
                    modifier = Modifier.fillMaxWidth().clickable { onItemClick(scenario.id) },
                ) {
                    Column(modifier = Modifier.padding(16.dp)) {
                        Text(scenario.title, style = MaterialTheme.typography.titleMedium)
                        Text(scenario.description, style = MaterialTheme.typography.bodySmall)
                        Text(scenario.ndkApi, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary)
                        Text(scenario.linkedLib, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.secondary)
                    }
                }
            }
        }
    }
}
