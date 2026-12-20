package ai.githubforksync.mobile

import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.FrameMetrics
import android.view.Window
import androidx.activity.ComponentActivity

/**
 * 验证用帧耗时采样：仅当 Intent extra `frameStats=true` 时启用，
 * 把每帧 TOTAL_DURATION 与分项耗时输出到 logcat，供 `scripts/perf-check.ps1` 统计。
 */
internal class PerfFrameRecorder(private val activity: ComponentActivity) {
    private val handler = Handler(Looper.getMainLooper())
    private val listener = Window.OnFrameMetricsAvailableListener { _, metrics, _ ->
        val totalNs = metrics.getMetric(FrameMetrics.TOTAL_DURATION)
        if (totalNs > 0) {
            val layout = metrics.getMetric(FrameMetrics.LAYOUT_MEASURE_DURATION)
            val draw = metrics.getMetric(FrameMetrics.DRAW_DURATION)
            val sync = metrics.getMetric(FrameMetrics.SYNC_DURATION)
            val input = metrics.getMetric(FrameMetrics.INPUT_HANDLING_DURATION)
            val animation = metrics.getMetric(FrameMetrics.ANIMATION_DURATION)
            Log.i(
                TAG,
                "frame_ms=${totalNs / 1_000_000.0} layout_ms=${layout / 1_000_000.0} " +
                    "draw_ms=${draw / 1_000_000.0} sync_ms=${sync / 1_000_000.0} " +
                    "input_ms=${input / 1_000_000.0} anim_ms=${animation / 1_000_000.0}",
            )
        }
    }

    fun start() {
        activity.window.addOnFrameMetricsAvailableListener(listener, handler)
    }

    fun stop() {
        try {
            activity.window.removeOnFrameMetricsAvailableListener(listener)
        } catch (_: Throwable) {
            // Activity 已销毁时忽略移除监听失败。
        }
    }

    private companion object {
        const val TAG = "GfsFramePerf"
    }
}
