use std::{
    path::Path,
    process::{Command, Output},
};

#[derive(Clone, Debug)]
pub struct Device {
    pub serial: String,
    pub transport: Transport,
    pub product: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Fastboot,
    Heimdall,
}

#[derive(Clone, Debug)]
pub struct DeviceCheck {
    pub unlocked: bool,
    pub userspace_fastboot: Option<bool>,
    pub details: String,
}

fn run(program: &str, args: &[&str]) -> Result<Output, String> {
    Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("Could not start {program}: {error}. Install it and make sure it is on PATH."))
}

fn output_text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

pub fn find_fastboot_devices() -> Result<Vec<Device>, String> {
    let output = run("fastboot", &["devices", "-l"])?;
    if !output.status.success() {
        return Err(format!("fastboot devices failed: {}", output_text(&output).trim()));
    }

    let devices = output_text(&output)
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let serial = fields.next()?;
            fields.next()?;
            let product = line
                .split_whitespace()
                .find_map(|field| field.strip_prefix("product:"))
                .map(str::to_owned);
            Some(Device {
                serial: serial.to_owned(),
                transport: Transport::Fastboot,
                product,
            })
        })
        .collect();
    Ok(devices)
}

pub fn check_fastboot_device(device: &Device) -> Result<DeviceCheck, String> {
    let unlocked = run("fastboot", &["-s", &device.serial, "getvar", "unlocked"])?;
    let unlocked_text = output_text(&unlocked).to_ascii_lowercase();
    let is_unlocked = unlocked_text.contains("unlocked: yes")
        || unlocked_text.contains("unlocked: true")
        || unlocked_text.contains("device is unlocked");
    let is_locked = unlocked_text.contains("unlocked: no")
        || unlocked_text.contains("unlocked: false")
        || unlocked_text.contains("device is locked");

    let userspace = run("fastboot", &["-s", &device.serial, "getvar", "is-userspace"])?;
    let userspace_text = output_text(&userspace).to_ascii_lowercase();
    let userspace_fastboot = if userspace_text.contains("is-userspace: yes")
        || userspace_text.contains("is-userspace: true")
    {
        Some(true)
    } else if userspace_text.contains("is-userspace: no")
        || userspace_text.contains("is-userspace: false")
    {
        Some(false)
    } else {
        None
    };

    let details = if is_locked {
        "Bootloader reports locked. Unlock it with the device maker's instructions; unlocking usually erases user data.".to_owned()
    } else if !is_unlocked {
        format!(
            "Could not verify the unlock state. Flashing is disabled. Device response: {}",
            unlocked_text.trim()
        )
    } else {
        match userspace_fastboot {
            Some(true) => "Unlocked; fastbootd is active.".to_owned(),
            Some(false) => "Unlocked; bootloader fastboot is active. Reboot to fastbootd before flashing a dynamic system partition.".to_owned(),
            None => "Unlocked; fastbootd state is unknown. Confirm the device's supported flashing mode before continuing.".to_owned(),
        }
    };

    Ok(DeviceCheck {
        unlocked: is_unlocked && !is_locked,
        userspace_fastboot,
        details,
    })
}

pub fn flash_gsi(device: &Device, image: &Path) -> Result<String, String> {
    if device.transport != Transport::Fastboot {
        return Err("This Samsung Download Mode transport cannot flash a GSI image directly. Use a device-specific recovery/fastbootd guide.".to_owned());
    }
    let check = check_fastboot_device(device)?;
    if !check.unlocked {
        return Err(format!("Flash stopped: {}", check.details));
    }
    if check.userspace_fastboot != Some(true) {
        return Err("Flash stopped: reboot the device to fastbootd and verify its state before flashing a dynamic system partition.".to_owned());
    }
    let image = image
        .to_str()
        .ok_or_else(|| "Image path is not valid Unicode for the fastboot command.".to_owned())?;
    let output = run("fastboot", &["-s", &device.serial, "flash", "system", image])?;
    if output.status.success() {
        Ok(output_text(&output).trim().to_owned())
    } else {
        Err(format!("fastboot flash system failed: {}", output_text(&output).trim()))
    }
}

pub fn find_heimdall() -> Result<String, String> {
    let output = run("heimdall", &["version"])?;
    if output.status.success() {
        Ok(output_text(&output).trim().to_owned())
    } else {
        Err("Heimdall is not available. Install a trusted Heimdall build and required USB drivers.".to_owned())
    }
}
