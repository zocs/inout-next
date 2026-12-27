# inout

preview.6 源码修复 Unix 大目录启动阻断，将初始化移出异步线程，记住所选目录，并默认开启局域网共享以显示二维码。Android 增加主动申请文件访问和原生目录选择，构建号100008。Ubuntu18.04／glibc2.27 服务验证与 Tauri／WebKitGTK 桌面兼容性分别记录。详见 [preview.6](docs/distribution/preview-0.1.1-6.md) 的各平台产物、签名和运行范围。


上一构建检查点：[0.1.1-preview.5](docs/distribution/preview-0.1.1-5.md)，包含磨砂连接界面与本地 Intel macOS／iOS ARM64、Linux／Android ARM64 编译产物。Android 和 iOS 产物未签名，编译、包检查与真机／安装验证分别记录，详见发布指南。

preview.5 的连接界面改进将更大的二维码和主地址放在最前面。展开“网络地址”可一键切换
主地址，点击“放大二维码”可专注扫码。本次会话保持选择，切换不会修改服务监听。
当前界面参考 Fluent／macOS 的磨砂材质，默认保留简短状态；端口、存储和生命周期
说明收进“共享说明”，启停操作放在设置前方，不再浮动遮挡内容。
启动展示增加短暂的像素信号，支持减少动态效果，不额外延长启动。preview.4 安装包尚不包含这些改进。

当前 [Android 后台共享源码](docs/distribution/android-background.md)增加了前台服务与通知停止、地址打开/复制/二维码，以及紧凑的移动端设置面板。已发布的旧预览仍保留各自记录的行为。

独立实现的 Rust HTTP 文件服务、静态 Next.js 文件管理页面和 Tauri 桌面/Android/iOS 宿主。桌面端选择共享目录，Android 默认使用应用私有存储，也可授权后选择外部目录，其他设备通过浏览器上传、下载和管理文件。品牌配置、存储提供者、功能模块和原生生命周期分开设计，便于替换名称或扩展平台。应用显示名为 **inout**，仓库及分发 slug 保留 **inout-next**。

后续应用采用 Rust 原生绘制的 GUI，Next.js 继续用于通过 HTTP 访问的浏览器文件管理器。现有 Tauri 安装包属于过渡预览。[原生 GUI 评估](docs/native-gui_zh.md)记录 egui、Slint、Iced 的取舍、Linux 初测结果，以及正式选型前的平台、输入法和无障碍验收要求。

当前源码是实验性 **0.1.1**。下载 [preview.6](docs/distribution/preview-0.1.1-6.md) 获取 macOS Intel、未签名 iOS ARM64、开发证书签名 Android ARM64、Linux x64 桌面／服务和 Windows x64 包。Apple Silicon、Windows x86 继续保留早期预览。各平台运行、真机、安装升级、签名和商店验证范围分别记录，尚无稳定正式版本。

- [English README](README.md)
- [全部文档索引与当前状态](docs/README.md)
- [需求](docs/requirements.md) · [路线图](ROADMAP.md) · [平台状态](docs/platforms.md)
- [架构](docs/architecture.md) · [API v1](contracts/api-v1.md) · [模块](docs/modules.md)
- [品牌与身份](docs/branding.md) · [设计系统](DESIGN.md) · [包体积与运行依赖](docs/distribution/size-and-runtime.md)
- [分享地址、二维码与网络推荐](docs/network-selection.md)
- [原生 GUI 选型与性能验收](docs/native-gui_zh.md)
- [应用商店前期准备](docs/distribution/store-readiness.md) · [隐私数据清单](docs/distribution/privacy-data-inventory.md)
- [签名复用与应用身份](docs/distribution/signing.md)

## 启动文件服务

构建固定使用 Rust 1.99.1、Node 26.13.1；Python 脚本用于配置生成、打包和验证。运行已打包的 CLI 文件服务及静态网页不需要 Node 或 Python。

```sh
npm ci --prefix apps/web
npm --prefix apps/web run build
cargo run -p share-cli --locked -- \
  --root /path/to/shared-folder --web-dir apps/web/out \
  --listen 127.0.0.1:5050
```

把 `/path/to/shared-folder` 换成已有目录，再打开 `http://127.0.0.1:5050`。共享目录必须与网页资源目录分开。默认只读，Ctrl-C 停止服务。

添加 `--writable` 可明确启用上传、创建目录及存储提供者支持的重命名、移动、复制，无须强制设置访问密钥。不设置密钥时，已发布文件的删除权限保持关闭。如果需要保护全部文件访问并启用删除，在共享目录外生成密钥文件，读取后填入浏览器：

```sh
python3 scripts/create_key.py ./access.key
cargo run -p share-cli --locked -- \
  --root /path/to/shared-folder --web-dir apps/web/out \
  --listen 0.0.0.0:5050 --writable --key-file ./access.key
```

其他设备使用共享电脑的局域网地址访问。配置密钥后，文件 API 都需要验证；HTTP 本身不加密密钥和文件内容。`--modules files` 会关闭上传和管理路由，更多参数见 `share-server --help`。

当前源码支持英语、简体中文、繁体中文、跟随系统语言及四种本地主题，默认使用参考 Radix Slate/Indigo 的中性色与蓝色操作色。切换语言或主题保留文件操作与传输状态。这些功能及可不设密钥的写入策略已包含在 preview.4；旧下载包保留各自指南记录的行为。

## 桌面宿主

安装所在平台的 Tauri 构建依赖，然后执行：

```sh
npm ci --prefix apps/desktop
npm --prefix apps/desktop run dev
```

桌面宿主通过系统对话框选择目录，设置仅本机或局域网访问、上传和管理权限、访问密钥，再启动服务并打开文件管理窗口。页面重载后显示实际运行设置，状态接口不会返回访问密钥。关闭文件管理窗口会停止共享。

Rust 服务库已支持运行期间原子更新权限和密钥，并提供有界传输记录。已接纳的任务保留开始时的权限快照。原生实时设置控件，以及认证状态切换时浏览器传输任务的完整所有权处理仍待实现；当前宿主仍在停止共享后修改访问设置。

保留可复用的点阵字标，随产品配置更名。启动呈现使用轻量过渡，跟随实际就绪状态结束，没有强制等待，并尊重系统“减少动态效果”设置。清理时间读取实际 CSS 过渡时长和延迟，上限一秒；退出动画期间，已就绪的控件始终可以操作。

在原生宿主内，五秒内激活应用名称按钮五次可打开临时诊断面板；键盘操作同样可用。下载缓冲可在 16–128 KiB 间按 16 KiB 调整，默认 128 KiB，只影响后续下载。面板可对相对共享文件路径进行一次只读本机回环测速，选择 1/2/4/8 个连接，最多读取文件前 64 MiB，整体超时 30 秒；测试文件必须非空，且每个连接至少分到一个字节。可取消测试，关闭诊断或停止共享会恢复默认值。结果反映共享设备上的本机采样，不能代表另一台设备的网络速度；HTTP 文件管理窗口没有原生诊断权限。

Linux 原生生产编译：

```sh
npm --prefix apps/desktop run tauri -- build --no-bundle -- --locked
```

## Android 共享

[Preview.4](docs/distribution/preview-0.1.1-4.md) 减少主题切换的重复绘制，
保留紧凑开始/停止按钮、状态刷新优化与矢量二维码。同机模拟器中主题切换
p95 帧耗时改善约61%，滚动暂未证明改善。签名 direct APK 构建号为100006，
保留原 direct 包名与证书；旧 `.preview` 数据仍独立，不自动迁移。

Android 宿主默认共享应用私有存储，也可主动授权后选择外部目录，由另一台设备的浏览器管理。启用上传/管理，生成访问密钥，再启动共享并使用页面显示的局域网地址。上传文件在停止、重启及 Activity 重建后保留；清除应用数据或卸载会删除文件。preview.6 已加入分页的原生目录选择器；文件导入界面和本机文件管理窗口仍待实现。

已发布的 0.1.0-preview.2 共享时需要保持应用在屏幕上，Home 或系统返回键会停止共享，回来后需手动启动。当前源码已加入前台 Service 与通知停止，后台和设备验证范围见 [后台共享指南](docs/distribution/android-background.md)。SAF 目录授权仍待实现。早期预览渠道保留 `io.github.zocs.inoutnext.preview` 包名与原证书；显式的 canonical direct 渠道独立安装，不自动迁移文件。

## Apple 构建与自动测试

当前源码默认使用 **5050**，避开 macOS 常见的 5000 系统服务冲突。启动时直接尝试绑定；端口被占用则加一，最多连续尝试 20 个端口，不越过 65535。原生设置保留实际成功的端口供下次启动，连接时以页面显示或程序输出的地址为准。
0.1.1 预览包含这些 Apple 与布局更新。macOS CLI 已完成 5 小时 3 分钟、362 轮传输验证，零失败；iPhone/iPad 短功能测试通过，iOS 长测仍受模拟器控件与键盘焦点失败限制，未完成五小时通过验证。
[0.1.1 preview.1 下载与使用说明](docs/distribution/preview-0.1.1.md)提供五份 CLI ZIP 和六份桌面包。主 CI 六个阶段通过；iOS 独立 Intel 流水线在 iOS 18.6 模拟器通过三项原生测试。Android 附件未签名，iOS 没有签名安装包。
被拒绝的上传会明确关闭对应 HTTP/1.x 连接，让后续操作建立新连接，避免复用尚有未读数据的失效连接。

macOS 已完成 app/DMG 构建，以及移动目录后的窗口启动和原生正常退出验证。iOS 15+ 宿主只共享应用私有存储，进入后台停止，返回后手动启动；iOS 26.5 x86_64 模拟器已通过实际原生传输、带密钥文件管理、重启保留和未完成上传取消测试。应用显式链接 Rust 静态库，仅依赖 Apple 系统库。真机、目录授权、IPv6、签名和商店验收分别保留。

使用 python3 scripts/verify_apple.py --platform macos，或 --platform ios --simulator 加已启动的 iPhone 标识进行构建后自动测试。macOS 的 --launch-only 验证窗口、移动运行与退出，不宣称完整控件交互；本机完整 XCUITest 受系统 Automation Mode 授权限制。前置工具、npm 命令、已配置的串行 iOS CI 阶段和验证范围见 [Apple 指南](docs/distribution/apple-preview.md)。布局分组和自适应列参考 SwiftUI 与 shadcn，来源记录在 [DESIGN.md](DESIGN.md)。

## 验证与打包

```sh
python3 scripts/sync_product.py --check
python3 -m unittest discover -s tests -v
npm --prefix apps/web run typecheck
npm --prefix apps/web run build
cargo fmt --all -- --check
cargo fmt --manifest-path apps/desktop/src-tauri/Cargo.toml -- --check
cargo test --workspace --locked
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --manifest-path apps/desktop/src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo build -p share-cli --locked
npm --prefix apps/web run test:e2e
python3 scripts/verify_runtime.py --mib 128
```

浏览器测试使用真实 Rust 服务和文件系统，原生命令边界模拟与实际设备测试分别记录。可在 `apps/web` 中运行 `npx playwright install --with-deps chromium` 安装测试浏览器，或通过 `PLAYWRIGHT_CHROMIUM_EXECUTABLE` 指定已有 Chromium。

Android 扩展增加了真实资源/索引、Kotlin 文件系统、私有宿主和前台生命周期检查。实际 release APK 已用于认证 HTTP 操作、浏览器上传/下载、监听关闭、重启文件保留及 Activity 生命周期测试；模拟器结果与真机、商店验收分别记录。此前使用完整文件校验的核心对比测量了 128 KiB 缓冲及原句柄 Range 定位，并与旧引擎、FileInfra 实际发布的 dufs 对照。[体积与运行报告](docs/distribution/size-and-runtime.md) 同时记录下载耗时、多连接峰值内存和本机缓存采样边界；这些结果尚不能代表 GUI 或物理局域网性能。

[桌面检查点 c004d68](https://github.com/zocs/inout-next/actions/runs/43649949553) 已按顺序通过全部五个目标。下载后的五份 CLI ZIP、六份原生包已核对程序架构及本轮测试的全部 35 个网页资源，Debian 包与 Windows 安装器的生成身份检查也已通过。产物验证与安装、真机、离线运行及签名验收分别记录。

[CI 工作流](.github/workflows/ci.yml) 使用仓库级单队列：Linux 验证、Android arm64、Windows x86/x64，随后 macOS arm64/x64 和新配置的 iOS 模拟器阶段；矩阵均设置 `max-parallel: 1`。Android 复用 Linux 已测网页导出，验证 Cargo 子进程锁文件、优化后的未签名 APK、manifest、资源、ABI、ELF 和原生 ZIP 对齐，再进行直接预览签名。macOS 只编译一次，随后仅对 `hdiutil create` 的资源繁忙错误最多尝试三次打包；其他错误立即失败。Windows 离线便携版和旧 Linux 兼容版仍有独立里程碑。

Android preview.2 来自 [4dd4b51 的 CI 43704226914](https://github.com/zocs/inout-next/actions/runs/43704226914)，六个目标全部串行通过。签名后的 arm64 APK 为 15.39MiB；[安装指南](docs/distribution/android-preview.md) 记录精确字节、校验值、各桌面目标32项原生测试、53工具/91浏览器/7Kotlin测试，以及单独的模拟器运行证据。

此前的多语言与实时权限核心检查点已通过 [abeabd1 的 CI 43744797175](https://github.com/zocs/inout-next/actions/runs/43744797175)，六个目标全部串行成功。各桌面目标通过33项宿主测试，Linux另通过53项工具和131项浏览器测试；Android通过七项Kotlin测试、锁定依赖的arm64实际编译及APK检查。五份服务端ZIP、六份桌面包和未签名APK均与本轮已测试的36个网页资源一致。[平台状态](docs/platforms.md)记录核心测试数量与尚未完成的设备验收，[体积报告](docs/distribution/size-and-runtime.md)分别记录本检查点和已发布预览的测量。

```sh
cargo build -p share-cli --release --locked
python3 scripts/package_portable.py --binary target/release/share-server \
  --target linux-x64 --output .local/packages
```

ZIP 包含固定名称的服务程序、构建好的 `web/`、产品配置、许可证和运行说明，不包含密钥或构建工具。运行 CLI ZIP 与运行 Tauri 桌面包的依赖不同。

## 从初期准备应用商店

[商店调研](docs/distribution/store-readiness.md) 按 2026-11-14 的官方要求分别记录 Google Play、F-Droid、iOS/iPadOS 和 Mac App Store。Android 需要当前 API 36 提交目标、16 KB 实际运行、SAF 目录授权、正确的前台服务，以及真实 F-Droid 源码构建 recipe；前台 APK 预览并不代表通过这些关卡。Apple 需要分别实现 iOS 前台共享和 Mac App Store 沙盒、签名及隐私要求。稳定应用身份、独立构建号、签名延续、第三方许可及真实的数据/传输安全披露都纳入早期设计。iOS 已有本地模拟器产物，真机签名与商店审核仍未完成。

## 当前范围

新项目没有 dufs 依赖、复制的服务端或 sidecar；文件操作由 Rust 实现，Next.js 只导出静态网页。模块使用明确接口和配置注册，尚未实现动态第三方插件 ABI。修改 `product.json` 后同步和重建即可更换网页、窗口显示名称及便携包文件名；`config/native-identity.json` 单独保存关联的应用 ID、稳定安装名和 WiX 升级 UUID。显示改名时，系统安装名保持稳定；更换安装身份需要明确迁移和平台升级验证。

上传默认上限 2 GiB，支持连续流式传输，尚无断点续传和崩溃恢复。目录复制未实现。Windows 的文件及目录移动、重命名暂时关闭，上传和复制需要支持硬链接的文件系统；Linux/Android/Apple 使用原生排他重命名。服务端拒绝根目录修改、路径越界、符号链接分享和隐式覆盖。

传输完成或取消后，磁盘上保留空的内部 `INOUTTMP` 目录，避免并发上传竞争临时目录清理。公共列表隐藏该目录，取消操作仍会移除未发布文件；进程或系统崩溃后的恢复仍待实现。

公共网页资源必须经过存储提供者确认隔离，启动时生成不可变快照，上限 128 MiB、10,000 个资源文件、128 层目录，Unix 通过硬链接数和祖先身份验证，Linux 另检查有界挂载拓扑；Windows 保留最多 100,000 个共享条目的身份扫描。初始化在阻塞工作线程上执行，无法证明隔离时拒绝网页启动；CLI 可省略 `--web-dir` 仅提供 API。文件系统范围下载在原句柄上定位，纯流式提供者保留向前读取支持；完整 ETag/If-Range 验证和持久续传尚未实现。部分文件系统操作同步执行，会话保存在进程内，HTTPS 反向代理的来源策略仍待设计。支持范围见[平台状态](docs/platforms.md)。
