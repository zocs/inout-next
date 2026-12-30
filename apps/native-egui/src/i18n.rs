use std::sync::atomic::{AtomicUsize, Ordering};
static LANGUAGE: AtomicUsize = AtomicUsize::new(0);
pub fn language() -> usize {
    LANGUAGE.load(Ordering::Relaxed)
}
pub fn set_language(value: usize) {
    LANGUAGE.store(value.min(2), Ordering::Relaxed);
}
pub fn text(key: &'static str) -> &'static str {
    let chinese = match key {
        "Choose files" => ("选择文件", "選擇檔案"),
        "Clear" => ("清除", "清除"),
        "files selected (read-only)" => ("个文件（只读）", "個檔案（唯讀）"),
        "Close to background" => ("关闭时转入后台", "關閉時轉入背景"),
        "Background" => ("转入后台", "轉入背景"),
        "Other addresses" => ("其他地址", "其他位址"),
        "Theme" => ("主题", "主題"),
        "System" => ("跟随系统", "跟隨系統"),
        "Light" => ("浅色", "淺色"),
        "Dark" => ("深色", "深色"),
        "Read-only" => ("只读", "唯讀"),
        "Home" => ("首页", "首頁"),
        "Settings" => ("设置", "設定"),
        "Share files" => ("分享文件", "分享檔案"),
        "Folder" => ("目录", "目錄"),
        "Choose folder" => ("选择目录", "選擇目錄"),
        "Downloads" => ("下载", "下載"),
        "Documents" => ("文档", "文件"),
        "Pictures" => ("图片", "圖片"),
        "Access" => ("访问权限", "存取權限"),
        "Upload" => ("上传", "上傳"),
        "Manage" => ("管理", "管理"),
        "Rename" => ("重命名", "重新命名"),
        "Delete" => ("删除", "刪除"),
        "Apply permissions" => ("应用权限", "套用權限"),
        "Access key" => ("访问密钥", "存取金鑰"),
        "Optional" => ("可选", "選填"),
        "Enable tools" => ("启用工具", "啟用工具"),
        "Tools" => ("工具", "工具"),
        "Working…" => ("处理中…", "處理中…"),
        "Stop sharing" => ("停止服务", "停止服務"),
        "Start sharing" => ("开启服务", "啟動服務"),
        "Connect a device" => ("连接设备", "連線裝置"),
        "Copy" => ("复制", "複製"),
        "QR code" => ("二维码", "QR 碼"),
        "Prefer" => ("设为首选", "設為優先"),
        "Transfers" => ("传输记录", "傳輸紀錄"),
        "Access records" => ("访问记录", "存取紀錄"),
        "Dark appearance" => ("深色主题", "深色外觀"),
        "File port" => ("文件端口", "檔案連接埠"),
        "Language" => ("语言", "語言"),
        "About" => ("关于", "關於"),
        "Shared text" => ("共享文本", "共享文字"),
        "Refresh" => ("刷新", "重新整理"),
        "Send" => ("发送", "傳送"),
        "Edit" => ("编辑", "編輯"),
        "Edit text" => ("编辑文本", "編輯文字"),
        "Open in browser" => ("浏览器打开", "在瀏覽器開啟"),
        "Shared text changed. Refresh before sending." => (
            "共享文本已变化，请刷新后发送。",
            "共享文字已變更，請重新整理後傳送。",
        ),
        "Stop sharing?" => ("停止服务？", "停止服務？"),
        "Keep sharing" => ("继续分享", "繼續分享"),
        "Stop now" => ("确认停止", "確認停止"),
        "Close app" => ("停止并退出", "停止並結束"),
        "Unfinished transfers will be interrupted." => {
            ("未完成的传输将被中断。", "未完成的傳輸將中斷。")
        }
        "Deletion requires a configured access key." => (
            "删除需要配置密钥并完成鉴权。",
            "刪除需要設定金鑰並通過驗證。",
        ),
        "A friendlier file transfer tool you control." => (
            "也许是更友好的可控文件传输工具",
            "也許是更友好的可控檔案傳輸工具",
        ),
        _ => return key,
    };
    match language() {
        1 => chinese.0,
        2 => chinese.1,
        _ => key,
    }
}
