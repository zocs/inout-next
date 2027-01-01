# inout

[English](README.md)

inout 是局域网文件分享工具。在一台设备选择目录并开启服务，另一台设备通过浏览器打开链接或扫描二维码，按权限访问文件。

项目由独立 Rust 服务、React 静态管理界面和原生客户端组成，不依赖 dufs。Tauri 是过渡桌面/Android 客户端；当前优先完善遵循 Apple 设计规范的 egui 界面，Slint preview.4 保留作对比。

## 下载

[GitHub Releases](https://github.com/zocs/inout-next/releases)

| 版本 | 安装包 | 说明 |
| --- | --- | --- |
| Tauri 预览 | Android ARM64 APK；Windows x86/x64 portable ZIP；Linux x64 AppImage/DEB；macOS x64/ARM64 DMG | [preview.1](docs/distribution/0.1.2-preview.md) |
| Slint 预览.4 | Android ARM64；Windows x86/x64 portable；现代/Ubuntu 18.04 Linux AppImage；macOS x64/ARM64 | [preview.4](docs/distribution/0.1.2-preview.4.md) |
| egui 预览.6 | Android ARM64；Windows x86/x64 portable；现代/Ubuntu 18.04 Linux AppImage；macOS x64/ARM64 | [preview.6](docs/distribution/0.1.2-preview.6.md) |
| CLI 命令行 | Windows、Linux、macOS；文件名以 -cli.zip 结尾 | [preview.1](docs/distribution/0.1.2-preview.md) |

最新稳定版为 [0.1.1](https://github.com/zocs/inout-next/releases/tag/v0.1.1)。桌面应用已内置服务，无需另下 CLI。CLI 没有应用窗口，内部程序名为 share-server，适合服务器和脚本。

**每次新发布，包括预览版，必须在同一发布中提供 Android、Windows、Linux、macOS Intel、macOS Apple Silicon 和 iOS 真机应用包；缺少任一平台不得发布。** 历史桌面框架试验保留原记录，不符合这项新规则。

**Windows egui preview.6 已知问题：**已发布的 x86/x64 包缺少 Common Controls v6 应用清单，在 Windows 10 22H2 上启动时报 TaskDialogIndirect 入口点错误。开发分支已修复并在 Windows 虚拟机中确认通过 DLL 加载阶段，修复尚未发布；界面仍要求可用的 OpenGL 2.0+。

## 快速使用

1. 安装 Android APK，或解压/打开对应系统的桌面应用。
2. 选择共享目录。支持的客户端首次优先选择系统 Downloads 目录。
3. 设置权限和可选密钥，开启服务。
4. 在同一网络的另一台设备扫描二维码或打开显示的地址。
5. 使用结束后停止服务；停止会中断未完成传输。

文件默认端口 **7100**，可选工具服务 **7200**。端口占用时可能在限定范围内顺延，请使用实际显示的地址并允许相应端口通过防火墙。

## 功能

- 通过遵循服务端鉴权和权限的浏览器界面浏览、下载和流式上传文件。
- 上传先写暂存文件，成功后才发布到共享目录。
- 独立控制上传、管理、重命名和删除；删除需要配置密钥并完成鉴权。
- 选择首选网络地址，为各个地址显示二维码。
- 在规定范围内预览常见文本、图片、音视频和 PDF。
- egui 提供桌面侧栏、移动端分享/活动/设置标签栏、固定启停操作、图标按钮和原生状态控制；关闭时可选择后台运行或停止并退出，并记住选择。
- Tauri 预览提供首页/设置、指定文件共享、服务记录、托盘和可选共享文本/二维码工具。
- 原生试验使用原生控件，不附带浏览器引擎；功能范围与 Tauri 不同。

默认上传上限 **1 TiB**，可通过 CLI 调整；磁盘空间和文件系统限制仍适用。已通过 3 GiB 完整性与范围读取测试，尚未验证 70+ GiB 持续传输和持久断点续传。

## 兼容性

当前开发分支的 egui 默认开启“启用工具页”，用户主动关闭后会保存关闭状态。复制、浏览器打开和二维码按钮位于访问地址右侧，并提供悬停提示。Web 的“共享文件夹 / 工具”共用侧栏，手机宽度下入口位于页面上方。这些调整尚未包含在 preview.6 中。

| 平台或版本 | 当前要求与限制 |
| --- | --- |
| Windows Tauri | 需要已安装的 WebView2，不提供自带完整浏览器引擎的离线包。 |
| Windows 原生试验 | 无需 WebView2；精确发布包的 Windows 运行验收未完成。 |
| 现代 Linux | 当前 Tauri/egui 构建引用 GLIBC 2.39。 |
| Ubuntu 18.04 | 两个原生预览均提供独立 GLIBC 2.27 AppImage；已在匹配容器中以解压模式验证传输。 |
| macOS | 两个原生客户端的 Intel 分享、后台保活和托盘控制通过；未公证，旧版 macOS 和 ARM64 执行待验证。 |
| Android | Slint/egui 提供 ARM64 开发签名 APK；已在 API 36 的 ARM64 转译模拟器中验证，真机、旧版系统和省电行为另行验收。 |

HTTP 密钥用于授权，不加密文件和凭据，请在可信网络使用。Office、压缩包、HEIC 暂无内置预览，其他格式取决于浏览器解码器。详见[平台说明](docs/platforms.md)。

## 从源码构建

工具链：Rust **1.99.1**、Node **26.13.1**、Python **3.14**。运行发布包不需要 Node/Python。

    npm ci --prefix apps/web
    npm run build --prefix apps/web
    cargo run -p share-cli --locked -- --root /path/to/shared-folder --web-dir apps/web/out --listen 127.0.0.1:7100

目录必须存在，并与从目录加载的公开网页资源隔离。局域网可监听 0.0.0.0:7100。CLI 默认只读，配置见 share-server --help。

Slint 使用 preview/slint-app 分支，egui 使用 preview/egui-app 分支；每个分支设置独立 CARGO_TARGET_DIR。

| 客户端 | 网页导出完成后的构建命令 |
| --- | --- |
| Tauri | npm ci --prefix apps/desktop，然后 npm run tauri --prefix apps/desktop -- build |
| Slint | cargo build --manifest-path apps/native-slint/Cargo.toml --release --locked |
| egui | cargo build --manifest-path apps/native-egui/Cargo.toml --release --locked |

构建优先在受限资源的 Docker 容器中顺序执行；缺少交叉工具链时，macOS SDK 构建使用 Mac/Xcode。项目编译缓存最多保留两个版本。

## 开发

先在本地完成初步验证，积累一批完整改动后再 push，有限使用 GitHub Actions 补齐目标平台验证。启动 iOS 模拟器前检查本机及宿主机的 RAM、内存压力、交换空间和现有负载，串行执行或暂缓。iOS 真机签名分发及 egui 适配尚未完成；模拟器包和未签名归档不能满足新增发布要求。

    cargo test --workspace --locked
    python3 -m unittest discover -s tests
    npm run typecheck --prefix apps/web
    npm run test:e2e --prefix apps/web

浏览器测试使用 Rust HTTP 服务，原生 IPC 夹具明确模拟对应边界。编译、运行、安装和签名是独立检查。

## 文档

- [索引](docs/README.md) · [需求](docs/requirements.md) · [路线图](ROADMAP.md)
- [架构](docs/architecture.md) · [API](contracts/api-v1.md) · [模块](docs/modules.md)
- [设计](DESIGN.md) · [框架评估](docs/native-gui_zh.md) · [更新日志](CHANGELOG.md)
- [签名](docs/distribution/signing.md) · [隐私](docs/distribution/privacy-data-inventory.md)

## 许可

应用源码采用 [MIT](LICENSE)。依赖保留各自许可，分发时保留[第三方声明](THIRD_PARTY.md)及各版本附带的许可证。
