package ai.githubforksync.compose

/** 由 MainActivity 从 Intent 注入的一次性启动参数（便于 adb 验证）。 */
object AndroidBootstrap {
    @Volatile var fixture: Boolean = false
    @Volatile var page: String = "repos"
    @Volatile var theme: String? = null
}
