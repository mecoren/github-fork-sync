# 发布、灰度与回滚手册（mobile-cmp）

## 1. 版本号管理

- 唯一来源：`apps/mobile-cmp/version.properties` 中的 `VERSION_NAME`（`MAJOR.MINOR.PATCH`）与 `VERSION_CODE`（单调递增整数）。
- Gradle 读取该文件生成 `BuildConfig.VERSION_NAME`、`VERSION_CODE`、`IS_BETA` 以及 Android manifest 的 `versionName` / `versionCode`。
- 本地发版前先 bump 版本：

```powershell
cd apps/mobile-cmp
$env:JAVA_HOME = "D:\DevTools\env\Java\jdk-25.0.5.1+2"
powershell -File scripts/release.ps1 -Bump patch -Build
```

`-Bump` 支持 `none | build | patch | minor | major`；`-Build` 才会执行测试、Lint、JNI、APK/AAB 构建与校验。

## 2. 签名与 Secrets

正式发布必须配置以下 GitHub Actions secrets（禁止提交 keystore、密码或 `local.properties`）：

| Secret | 含义 |
|---|---|
| `MOBILE_CMP_KEYSTORE_BASE64` | release keystore 的 Base64 |
| `MOBILE_CMP_KEYSTORE_PASSWORD` | keystore 密码 |
| `MOBILE_CMP_KEY_ALIAS` | key alias |
| `MOBILE_CMP_KEY_PASSWORD` | key 密码 |

本地等效环境变量为 `MOBILE_CMP_KEYSTORE_PATH`、`MOBILE_CMP_KEYSTORE_PASSWORD`、`MOBILE_CMP_KEY_ALIAS`、`MOBILE_CMP_KEY_PASSWORD`，也可写入被忽略的 `apps/mobile-cmp/local.properties`（`mobileCmp.*`）。未配置时 `release.ps1` 回退本机 debug key 仅用于冒烟，脚本会给出警告；正式发布脚本带 `-RequireSigning` 会直接失败。

## 3. 构建校验（每次发版）

`scripts/release.ps1 -Build` 依次执行：

1. `build-desktop-jni.ps1` + `:composeApp:desktopTest` + `:composeApp:lintDebug`（`-SkipTests` 可跳过，仅限本地快速验证）；
2. `build-android-jni.ps1`（`arm64-v8a`、`x86_64`）；
3. `:composeApp:assembleRelease` 与 `:composeApp:bundleRelease`；
4. `apksigner verify --verbose` 校验 APK 签名；
5. 收集 `dist/github-fork-sync-mobile-<version>-android.apk`、`.aab`、对应 `.sha256` 与 `dist/build-info.json`。

常态化对标校验：`powershell -File scripts/parity-check.ps1`，输出 `dist/mobile-cmp-report.md`，覆盖单测/Lint、Miuix+SaltUI 集成、功能页面存在性、JNI 双 ABI、APK 产物与 APK 内 JNI 校验。

## 4. 渠道与触发

| 渠道 | 触发 | 版本 / tag | Release 类型 |
|---|---|---|---|
| Beta 灰度 | `main` 分支修改 `apps/mobile-cmp/**` 或 Rust 桥后推送 | `<base>-beta.<run_number>`；tag `mobile-cmp-v<base>-beta.<run_number>` | Pre-release（不影响 GPUI 的 Latest） |
| 手工 Beta | Actions → `mobile-cmp release` → `channel=beta`（可设 `dry_run=true` 只出 artifact） | 同上 | Pre-release（dry_run 不发布） |
| 正式版 | 推送 tag `mobile-cmp-v<base>`，或手动 `channel=stable` | `<base>`；tag `mobile-cmp-v<base>` | 正式 Release |

正式 tag 版本必须等于 `version.properties` 的 `VERSION_NAME`，否则 `prepare` 作业直接失败。正式发布强制 `-RequireSigning` 并校验 secrets。

推荐正式发版步骤：

```powershell
# 1. bump 版本并本地跑完整构建/测试
cd apps/mobile-cmp
$env:JAVA_HOME = "D:\DevTools\env\Java\jdk-25.0.5.1+2"
powershell -File scripts/release.ps1 -Bump patch -Build
# 2. 提交版本号变更并合并 main
# 3. 配置好 secrets 后打 tag 并推送
git tag mobile-cmp-v0.2.2
git push origin mobile-cmp-v0.2.2
```

## 5. 灰度发布与验收

1. Beta 构建先由 `parity-check.ps1` 与 `mobile-cmp` CI job 通过；
2. Release 页下载 Beta APK，在至少一台真机/模拟器完成 fixture 冒烟：仓库列表/筛选/详情/字段面板/令牌新增与重启保持/设置切换；
3. 观察崩溃、启动耗时、PSS 与用户反馈，无阻断问题后提升为正式 tag；
4. 商店分发（如后续上架 Google Play）使用 staged rollout：先 5% → 20% → 50% → 100%，每档观察至少 24 小时。

## 6. 回滚预案

- **应用层回滚**：保留历史 Beta/正式 Release 的 APK/AAB 与 `build-info.json`；发现阻断问题时停止推广当前版本，在 Release 中标记/下架问题包，并将上一稳定 tag 的资产重新提供下载。
- **代码回滚 + 热修**：`git revert` 问题提交，`VERSION_CODE` 必须大于问题版本（Android 不允许降级覆盖安装），重新 bump 并打新的 `mobile-cmp-v<base+1>` tag 发布；不要移动已发布的 tag。
- **配置/数据兼容**：`settings.json` 与 `tokens.dat` 只追加兼容字段；若新版本写坏数据，回滚版本需保证能读取旧数据（Rust `gfs-settings`/`gfs-vault` 保持向后兼容）。
- **紧急撤回清单**：确认问题版本号 → 标记 Release 为 pre-release/删除资产 → 通知测试与用户 → 发布修复正式版 → 更新 `prd/mobile-cmp/verification.md` 事故记录。
