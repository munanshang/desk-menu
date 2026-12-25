use std::process::Command;

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "DeskMenu";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn reg_exe() -> std::path::PathBuf {
    let root = std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"));
    root.join("System32").join("reg.exe")
}

fn command() -> Command {
    use std::os::windows::process::CommandExt;
    let mut command = Command::new(reg_exe());
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

/// 写入或移除当前用户的 Windows 开机启动项，不需要管理员权限。
pub fn apply(enabled: bool) -> Result<(), String> {
    if enabled {
        let exe = std::env::current_exe().map_err(|err| format!("无法获取程序路径：{err}"))?;
        let launch = format!("\"{}\" --startup", exe.to_string_lossy());
        let output = command()
            .args(["add", RUN_KEY, "/v", VALUE_NAME, "/t", "REG_SZ", "/d"])
            .arg(launch)
            .arg("/f")
            .output()
            .map_err(|err| format!("无法写入开机启动项：{err}"))?;
        if output.status.success() {
            Ok(())
        } else {
            Err(format!(
                "无法写入开机启动项：{}",
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        }
    } else {
        let output = command()
            .args(["delete", RUN_KEY, "/v", VALUE_NAME, "/f"])
            .output()
            .map_err(|err| format!("无法移除开机启动项：{err}"))?;
        if output.status.success() {
            return Ok(());
        }
        let query = command()
            .args(["query", RUN_KEY, "/v", VALUE_NAME])
            .output()
            .map_err(|err| format!("无法检查开机启动项：{err}"))?;
        if !query.status.success() {
            // 启动项原本就不存在，视为已关闭。
            Ok(())
        } else {
            Err(format!(
                "无法移除开机启动项：{}",
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        }
    }
}
