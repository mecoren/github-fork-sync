package ai.githubforksync.compose

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import ai.githubforksync.compose.platform.AndroidPlatformContext

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        AndroidPlatformContext.application = applicationContext
        AndroidBootstrap.fixture = intent?.getBooleanExtra("fixture", false) ?: false
        AndroidBootstrap.page = intent?.getStringExtra("page") ?: "repos"
        AndroidBootstrap.theme = intent?.getStringExtra("theme")
        setContent {
            App()
        }
    }
}
