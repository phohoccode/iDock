use crate::model::FixAction;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct FixExecutionResult {
    pub action_id: String,
    pub succeeded: bool,
    pub message: String,
}

/// Executes a vetted, non-destructive FixAction after explicit user confirmation.
pub fn apply_fix(action: &FixAction) -> FixExecutionResult {
    match action.id.as_str() {
        "start_amds" => {
            #[cfg(target_os = "windows")]
            {
                match Command::new("sc.exe")
                    .args(["start", "Apple Mobile Device Service"])
                    .output()
                {
                    Ok(out) if out.status.success() => FixExecutionResult {
                        action_id: action.id.clone(),
                        succeeded: true,
                        message: "Started Apple Mobile Device Service.".into(),
                    },
                    Ok(out) => FixExecutionResult {
                        action_id: action.id.clone(),
                        succeeded: false,
                        message: format!(
                            "Failed (may require Administrator terminal): {}",
                            String::from_utf8_lossy(&out.stdout).trim()
                        ),
                    },
                    Err(e) => FixExecutionResult {
                        action_id: action.id.clone(),
                        succeeded: false,
                        message: e.to_string(),
                    },
                }
            }
            #[cfg(not(target_os = "windows"))]
            FixExecutionResult {
                action_id: action.id.clone(),
                succeeded: false,
                message: "Not applicable on non-Windows hosts.".into(),
            }
        }
        "add_firewall_rule" => {
            #[cfg(target_os = "windows")]
            {
                match Command::new("netsh")
                    .args([
                        "advfirewall",
                        "firewall",
                        "add",
                        "rule",
                        "name=iDock AirPlay",
                        "dir=in",
                        "action=allow",
                        "protocol=TCP",
                        "localport=7000,7100",
                        "profile=private",
                    ])
                    .output()
                {
                    Ok(out) if out.status.success() => FixExecutionResult {
                        action_id: action.id.clone(),
                        succeeded: true,
                        message: "Added Private-network Windows Firewall rule 'iDock AirPlay'.".into(),
                    },
                    Ok(out) => FixExecutionResult {
                        action_id: action.id.clone(),
                        succeeded: false,
                        message: format!(
                            "Failed (run PowerShell as Administrator to add Firewall rule): {}",
                            String::from_utf8_lossy(&out.stdout).trim()
                        ),
                    },
                    Err(e) => FixExecutionResult {
                        action_id: action.id.clone(),
                        succeeded: false,
                        message: e.to_string(),
                    },
                }
            }
            #[cfg(not(target_os = "windows"))]
            FixExecutionResult {
                action_id: action.id.clone(),
                succeeded: false,
                message: "Not applicable on non-Windows hosts.".into(),
            }
        }
        _ => FixExecutionResult {
            action_id: action.id.clone(),
            succeeded: false,
            message: format!("Unknown fix action '{}'", action.id),
        },
    }
}
