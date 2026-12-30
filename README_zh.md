# inout

最低平台范围为 Android、Windows、Linux 和 macOS。egui 试验已补充 macOS Intel/Apple Silicon 独立应用 ZIP，无需 WebView2。Android 当前仍由 Tauri ARM64 预览提供；egui Android 适配属于正式采用前的待完成门槛，桌面编译不代表移动端支持。

[Preview.3](docs/distribution/0.1.2-preview.3.md) 增加 Windows x86/x64 与现代 Linux x64 的 egui/eframe Fluent 桌面对照包，复用同一 Rust 服务，内嵌网页资源而不带浏览器引擎。当前是英文、仅本轮设置的核心流程原型；Slint 仍是第一评估，两者均未被宣布为正式绘制器。

[0.1.2 preview.2](https://github.com/zocs/inout-next/releases/tag/v0.1.2-preview.2) 新增无需 WebView2 的 Slint 原生试验包：Windows x86/x64 ZIP 为 7.47/7.57 MiB，独立的 Ubuntu 18.04/glibc 2.27 AppImage 为 10.33 MiB。它们使用另一套评估界面，尚未覆盖 Tauri 的首页/设置分页、托盘、工具启用和单独文件选择流程。现代 Tauri AppImage 及其他平台包继续保留在 preview.1；Tauri Windows portable 仍依赖已安装的 WebView2，不发布数百 MB 的浏览器运行时包。详见[兼容版和框架范围](docs/distribution/0.1.2-preview.2.md)。

图形界面请选择 Windows 的 *-portable.zip、Linux 的 .AppImage/.deb 或 macOS 的
.dmg。*-cli.zip 是无桌面窗口的命令行版，适合无桌面服务器或脚本启动，使用方式
类似 dufs 命令程序，但服务由 inout 独立实现。桌面应用已内置服务，无需额外
下载 CLI 包；CLI 内部程序名仍为 share-server。

[0.1.2 预览版](https://github.com/zocs/inout-next/releases/tag/v0.1.2-preview.1)新增首页/设置导航、首次预置系统下载目录、常用目录快捷入口、桌面指定文件共享、每个地址独立二维码和服务记录。所选文件组成只读共享空间，不公开同目录的其他文件。桌面设置提供关闭后进入托盘，托盘显示本地化状态并提供停止和退出。可选工具页通过独立工具端口上的同一鉴权服务共享文本，并在本机生成二维码。默认上传上限改为 1 TiB，可用 --max-upload-bytes 调整。已验证真实 3 GiB 上传、落盘和下载哈希、后缀范围读取；尚不代表 70+ GiB 长时间稳定性。见[预览说明](docs/distribution/0.1.2-preview.md)。

inout 通过浏览器在设备间共享文件夹，由独立 Rust 服务、Vite + React 静态管理界面和 Tauri 桌面/移动端宿主组成。首个正式小版本为 [0.1.1](docs/distribution/0.1.1.md)，从 [GitHub Releases](https://github.com/zocs/inout-next/releases/tag/v0.1.1) 获取。下载前请查看包、运行及签名范围。

点击开始后，用同一网络的设备扫描主二维码或打开 URL。多地址默认折叠，支持切换主地址和放大二维码，无需重启。原生宿主记住文件夹，应用重建后仍需手动开始；停止关闭监听并取消未完成工作。

浏览器支持浏览、下载、流式上传、按能力启用的管理与受限文本/图片/媒体预览。上传和管理默认关闭，删除需要密钥。提供英文、简体中文、繁体中文、四套主题与键盘可用的恢复/返回顶部。磨砂界面有不透明和高对比度回退。

## 启动

使用 Rust 1.99.1、Node 26.13.1、Python 3.14 构建，交付程序和网页不需要 Node/Python。

    npm ci --prefix apps/web
    npm run build --prefix apps/web
    cargo run -p share-cli --locked -- --root /path/to/shared-folder --web-dir apps/web/out --listen 127.0.0.1:7100

打开 http://127.0.0.1:7100。目录必须存在，与界面资源分离。默认只读，Ctrl-C 停止。监听 0.0.0.0 可在可信局域网共享。原生/CLI 首选 7100，仅遇到端口占用时尝试最多 20 个连续端口。

    python3 scripts/create_key.py ./access.key
    cargo run -p share-cli --locked -- --root /path/to/shared-folder --web-dir apps/web/out --listen 0.0.0.0:7100 --writable --key-file ./access.key

密钥放在共享目录外，在接收端浏览器输入。HTTP 鉴权限制访问，不加密密钥或文件。仅启用 files 会移除上传/管理路由，限额见 share-server --help。无效列表或操作回执显示恢复入口；结果不确定时先刷新目标再重试。

## 原生应用

运行 npm ci --prefix apps/desktop，再执行 npm run tauri --prefix apps/desktop -- dev。桌面默认局域网共享，提供隔离本机管理窗口，选择器从上次目录打开，为下次启动保留实际端口。Unix 启动不再遍历无关共享文件。

Android 首次优先选择可用的系统下载目录，私有目录作为回退；选择外部目录时申请对应版本的授权，开始时重新检查。前台服务在切换应用后保留共享，提供通知停止。声明最低 API 24，旧 WebView、Android 10 外部访问和真机行为仍需独立验证。

iOS 仅在前台共享私有存储，离开即停止，返回后手动开始。未签名 ARM64 编译及模拟器测试不代表真机安装或签名。

[Slint 可选试验](apps/native-slint/README.md)复用独立 share-host 和内嵌网页，提供独立实时权限、原生主题、诊断及密钥剪贴板保护，尚未替代正式 Tauri 宿主。见[原生评估](docs/native-gui_zh.md)和[许可](apps/native-slint/THIRD_PARTY.md)。

## 验证

    npm run typecheck --prefix apps/web
    npm run test:build --prefix apps/web
    npm run build --prefix apps/web
    cargo test --workspace --locked
    cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
    cargo test --manifest-path apps/native-slint/Cargo.toml --locked
    python3 -m unittest discover -s tests
    npm run test:e2e --prefix apps/web

浏览器测试使用真实 Rust HTTP，原生宿主浏览器用例明确模拟 Tauri IPC。[平台](docs/platforms.md)和[发行指南](docs/distribution/0.1.1.md)区分编译、运行、安装升级、签名与设备验收。

存储层负责根目录限制、安全发布和取消，HTTP 强制授权和限额。公开资源使用受限快照、压缩及条件请求；底层工作完成后才释放上传祖先目录保留。品牌来自 product.json，稳定安装/资源/升级身份来自 config/native-identity.json；改名必须保留身份和签名渠道。

- [English](README.md) · [文档](docs/README.md)
- [需求](docs/requirements.md) · [路线图](ROADMAP.md) · [架构](docs/architecture.md)
- [API](contracts/api-v1.md) · [模块](docs/modules.md) · [品牌](docs/branding.md) · [设计](DESIGN.md)
- [地址](docs/network-selection.md) · [签名](docs/distribution/signing.md) · [隐私](docs/distribution/privacy-data-inventory.md) · [商店](docs/distribution/store-readiness.md)

历史预览保留原包。正式发行不代表商店验收、真机许可或所有历史系统的兼容承诺。
