package ai.githubforksync.mobile

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import ai.githubforksync.mobile.platform.AndroidPlatformContext

class MainActivity : ComponentActivity() {
    private var frameRecorder: PerfFrameRecorder? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        AndroidPlatformContext.application = applicationContext
        AndroidBootstrap.fixture = intent?.getBooleanExtra("fixture", false) ?: false
        AndroidBootstrap.page = intent?.getStringExtra("page") ?: ""
        AndroidBootstrap.theme = intent?.getStringExtra("theme")
        if (intent?.getBooleanExtra("frameStats", false) == true) {
            frameRecorder = PerfFrameRecorder(this).also { it.start() }
        }
        setContent {
            App()
        }
    }

    override fun onDestroy() {
        frameRecorder?.stop()
        frameRecorder = null
        super.onDestroy()
    }
}
