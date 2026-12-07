package ai.githubforksync.compose.core

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.jsonPrimitive

/**
 * Compose 侧的唯一状态容器。
 *
 * 命令全部直通 Rust；元数据每次重新读取，行数据只在 `tableRevision` 变化时
 * 拉取。忙碌时每 16ms 调用一次 `pump`，空闲时不轮询。
 */
class AppController(config: BridgeConfig) : AutoCloseable {
    private val native = NativeCore()
    private val handle: Long =
        native.create(CoreJson.encodeToString(BridgeConfig.serializer(), config))
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)

    private val _meta = MutableStateFlow(
        CoreJson.decodeFromString<MetaSnapshot>(native.meta(handle)),
    )
    val meta: StateFlow<MetaSnapshot> = _meta.asStateFlow()

    private var rowsRevision = -1L
    private val _rows = MutableStateFlow(RowsSnapshot(tableRevision = -1))
    val rows: StateFlow<RowsSnapshot> = _rows.asStateFlow()

    private val _effects = MutableSharedFlow<EffectDto>(extraBufferCapacity = 32)
    val effects: SharedFlow<EffectDto> = _effects.asSharedFlow()

    private var pumpJob: Job? = null
    private var toastJob: Job? = null
    private var toastSignature = -1L
    private var closed = false

    init {
        refresh()
    }

    fun dispatch(command: CoreCommand): String? {
        val result = native.command(
            handle,
            CoreJson.encodeToString(CoreCommand.serializer(), command),
        )
        refresh()
        return result
    }

    fun setViewportWidth(width: Double) {
        dispatch(CoreCommand.SetViewportWidth(width))
    }

    fun takeScrollTarget(): Int? = native.scrollTarget(handle).takeIf { it >= 0 }?.toInt()

    fun windowBounds(): WindowBoundsDto? =
        native.windowBounds(handle)?.let { CoreJson.decodeFromString<WindowBoundsDto>(it) }

    fun saveWindowBounds(bounds: WindowBoundsDto) {
        dispatch(
            CoreCommand.SaveWindowBounds(
                x = bounds.x,
                y = bounds.y,
                width = bounds.width,
                height = bounds.height,
                maximized = bounds.maximized,
            ),
        )
    }

    fun saveToken(name: String, value: String): Boolean {
        val result = dispatch(CoreCommand.SaveToken(name, value)) ?: return false
        return CoreJson.parseToJsonElement(result).jsonPrimitive.booleanOrNull ?: false
    }

    fun editToken(id: String): TokenEditDto? {
        val result = dispatch(CoreCommand.EditToken(id)) ?: return null
        return CoreJson.decodeFromString<TokenEditDto>(result)
    }

    fun handleKey(key: String, control: Boolean, shift: Boolean, alt: Boolean, typing: Boolean): Boolean {
        val result = dispatch(
            CoreCommand.HandleKey(key, control, shift, alt, typing),
        ) ?: return false
        return CoreJson.parseToJsonElement(result).jsonPrimitive.booleanOrNull ?: false
    }

    fun appVersion(): String = native.appVersion()

    override fun close() {
        if (closed) {
            return
        }
        closed = true
        pumpJob?.cancel()
        toastJob?.cancel()
        scope.cancel()
        native.destroy(handle)
    }

    private fun refresh() {
        if (closed) {
            return
        }
        val meta = CoreJson.decodeFromString<MetaSnapshot>(native.meta(handle))
        _meta.value = meta

        if (meta.tableRevision != rowsRevision) {
            rowsRevision = meta.tableRevision
            _rows.value = CoreJson.decodeFromString<RowsSnapshot>(native.rows(handle))
        }

        val effectsJson = native.effects(handle)
        if (effectsJson != "[]") {
            CoreJson.decodeFromString<List<EffectDto>>(effectsJson)
                .forEach { _effects.tryEmit(it) }
        }

        schedulePump(meta)
        scheduleToast(meta.toast)
    }

    private fun schedulePump(meta: MetaSnapshot) {
        val busy = meta.loading || meta.checking || meta.syncing
        if (!busy) {
            pumpJob?.cancel()
            pumpJob = null
            return
        }
        if (pumpJob?.isActive == true) {
            return
        }
        pumpJob = scope.launch {
            while (isActive) {
                delay(16)
                if (native.pump(handle)) {
                    refresh()
                }
                val current = _meta.value
                if (!current.loading && !current.checking && !current.syncing) {
                    break
                }
            }
            if (native.pump(handle)) {
                refresh()
            }
        }
    }

    private fun scheduleToast(toast: ToastDto?) {
        if (toast == null) {
            toastJob?.cancel()
            toastJob = null
            toastSignature = -1
            return
        }
        if (toast.id == toastSignature && toastJob?.isActive == true) {
            return
        }
        toastSignature = toast.id
        toastJob?.cancel()
        toastJob = scope.launch {
            delay(toast.remainingMs.toLong().coerceAtLeast(16) + 20)
            native.pump(handle)
            // 强制重新排期：如果后续刷新仍看到同一个 Toast，说明时钟略早。
            toastSignature = -1
            refresh()
        }
    }
}
