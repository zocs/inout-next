# inout

**选择目录，浏览器连接，开始传输。**

[下载](https://github.com/zocs/inout-next/releases/latest) · [English](README.md) · [版本记录](docs/releases.md) · [路线图](ROADMAP.md)

在一台设备运行 inout，其他设备通过浏览器访问。文件留在局域网中，接收端无需安装客户端。项目使用独立 Rust 服务和 React 静态管理界面，不依赖 dufs 或云端中转。

## 下载

**稳定版：[0.1.1](https://github.com/zocs/inout-next/releases/tag/v0.1.1)。** 使用过渡 Tauri 客户端。原生开发优先推进 egui，Slint 保留作历史对比。

| 平台 | 稳定版 0.1.1 安装包 | 使用要求 |
| --- | --- | --- |
| Windows x64 | EXE 安装程序 | 需要已安装的 WebView2 |
| Android ARM64 | APK | 开发签名；真机验收仍有限 |
| Linux x64 | AppImage / DEB | 需要系统图形与桌面库 |
| macOS Intel | DMG | 未签名、未公证 |
| Apple Silicon / iOS | 暂无可安装稳定包 | [Apple 平台进度](docs/distribution/apple-preview.md) |

[选择附件并核对校验和](https://github.com/zocs/inout-next/releases/tag/v0.1.1)。桌面应用已内置服务；server.zip 或 cli.zip 没有应用窗口。未签名 iOS 归档仅供开发，不能直接安装到 iPhone。

**原生预览：[0.1.2-alpha.1](https://github.com/zocs/inout-next/releases/tag/v0.1.2-alpha.1)。** 提供 egui 桌面/Android 包，以及供自行签名的过渡 iOS 未签名 IPA。Windows 入口点问题已修复，仍要求 OpenGL 2.0+。各版本的包与运行限制见[版本记录](docs/releases.md)。

Alpha.1 的 Android APK 已改用 FileInfra 证书。此前 Debug 签名的安装需先备份文件并卸载，再安装新包；卸载会删除应用私有数据，详见[签名与安装限制](docs/distribution/0.1.2-alpha.1.md#known-limits)。

## 快速使用

1. 安装或解压对应设备的应用。
2. 选择目录或客户端支持的文件选集。
3. 设置权限和可选访问密钥，开启分享。
4. 另一台设备打开显示地址或扫描二维码。
5. 结束后停止服务；停止会中断未完成传输。

使用相同网络或自己的 VPN。文件通常使用 **7100**，可选工具页使用 **7200**。端口占用时以应用实际显示为准，并允许相应端口通过防火墙。

## 功能

- 在浏览器中浏览、下载和流式上传。
- 独立控制上传、管理、重命名和删除权限。
- 上传暂存成功后才发布；服务端检查授权和根目录边界。
- 启用工具模块后交换受限文本和生成二维码。
- 在规定范围内预览文本、图片、音视频和 PDF。
- 原生预览提供文件选集、各地址二维码、活动及托盘/通知控制。

默认上传上限 **1 TiB**，CLI 可调整；磁盘空间和文件系统限制仍适用。3 GiB 完整性及范围读取测试通过，70+ GiB 持续传输和持久断点续传尚未验证。Office、压缩包和 HEIC 暂无内置预览。

## 兼容性

| 平台 | 当前限制 |
| --- | --- |
| Windows | Tauri 需要 WebView2；egui 需要 OpenGL 2.0+，历史 preview.6 的入口点问题在 alpha.1 中修复。 |
| Linux | ubuntu18 原生 AppImage 要求 GLIBC 2.27，现代包要求 2.39。没有 FUSE 时可尝试 --appimage-extract-and-run。 |
| macOS | 按 Intel / Apple Silicon 选择。原生预览未签名、未公证，Apple Silicon 运行及旧系统待验收。 |
| Android | 原生 ARM64 包在 API 36 的 ARM64 转译模拟器运行；真机、旧系统和省电行为另行检查。 |
| iOS | 过渡宿主仅支持私有目录前台分享；alpha.1 提供需自行签名的 IPA，真机安装未验收，没有 egui 适配。 |

HTTP 密钥用于授权，不加密文件和凭据，请使用可信局域网或 VPN。[平台说明](docs/platforms.md)区分编译、运行、安装与签名。

## 开发

Alpha.1 egui 将桌面启停移到目录旁，强化预置目录入口，加入简短二维码/页面动画和减少动态效果选项。运行图标使用桌面圆角外框；alpha.1 已包含这些调整。

工具链：Rust **1.99.1**、Node **26.13.1**、Python **3.14**。发布应用无需 Node/Python。

    npm ci --prefix apps/web
    npm run build --prefix apps/web
    cargo run -p share-cli --locked -- --root /path/to/folder --web-dir apps/web/out

目录必须存在。CLI 默认只读、仅监听回环；局域网添加 --listen 0.0.0.0:7100。原生开发使用 preview/egui-app，历史对比使用 preview/slint-app，分别设置 CARGO_TARGET_DIR。

    cargo test --workspace --locked
    python3.14 -m unittest discover -s tests
    npm run typecheck --prefix apps/web
    npm run test:e2e --prefix apps/web

**CI note：**先本地验证，积累一批完整 commit 后再 push，有限使用 Actions 补齐平台缺口。完整打包流水线手动触发；构建通过不等于真机或签名验收。启动 iOS 模拟器前检查本机及宿主机 RAM、内存压力、交换空间和负载，串行执行或暂缓。

未来版本使用 alpha、beta、rc 到稳定版命名，必须包含 Android、Windows x86/x64、Linux AppImage、macOS Intel/Apple Silicon 和附自行签名说明的 iOS ARM64 IPA。历史标签保留原有范围，详见[发布规则](docs/distribution/release-policy.md)。

[文档](docs/README.md) · [架构](docs/architecture.md) · [API](contracts/api-v1.md) · [设计](DESIGN.md) · [更新日志](CHANGELOG.md)

## 许可

[MIT](LICENSE) © zocs。依赖保留各自许可，分发时保留[第三方声明](THIRD_PARTY.md)。
