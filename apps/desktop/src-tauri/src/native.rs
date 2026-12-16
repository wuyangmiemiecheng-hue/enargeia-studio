use super::*;
use std::os::windows::process::CommandExt;
use windows::Win32::{Foundation::*, UI::WindowsAndMessaging::*};

pub fn command(path: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(path);
    c.creation_flags(0x08000000);
    c
}
pub fn find(exe: &str) -> Option<PathBuf> {
    if let Some(chosen) = crate::tools::encoder(exe) {
        return Some(chosen);
    }
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths)
        .filter(|p| p.is_absolute())
        .map(|p| p.join(exe))
        .find(|f| f.is_file())
}

pub(super) fn executable(pid: u32) -> Option<PathBuf> {
    use windows::core::PWSTR;
    use windows::Win32::System::Threading::*;
    // SAFETY: the OS supplies the process handle. Close after querying its image, even on failure.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 32768];
        let mut n = buf.len() as u32;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        r.ok()?;
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..n as usize])))
    }
}
pub fn portable_roots() -> [PathBuf; 2] {
    [PathBuf::from(r"D:\Blender"), PathBuf::from(r"C:\Blender")]
}

pub fn choices() -> Vec<PathBuf> {
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    let mut out = vec![];
    // SAFETY: process snapshot only. Do not open unrelated process handles.
    unsafe {
        if let Ok(h) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut valid = Process32FirstW(h, &mut entry).is_ok();
            while valid {
                let n = entry.szExeFile.iter().position(|x| *x == 0).unwrap_or(260);
                if String::from_utf16_lossy(&entry.szExeFile[..n])
                    .eq_ignore_ascii_case("blender.exe")
                {
                    if let Some(p) = executable(entry.th32ProcessID) {
                        out.push(p)
                    }
                }
                valid = Process32NextW(h, &mut entry).is_ok();
            }
            let _ = CloseHandle(h);
        }
    }
    if let Some(p) = find("blender.exe") {
        out.push(p)
    }
    for d in portable_roots().into_iter().chain([
        r"C:\Program Files\Blender Foundation",
        r"D:\Program Files\Blender Foundation",
        r"C:\Program Files (x86)\Steam\steamapps\common\Blender",
    ].map(PathBuf::from)) {
        let dir = d;
        if dir.join("blender.exe").exists() {
            out.push(dir.join("blender.exe"))
        }
        if let Ok(entries) = fs::read_dir(dir) {
            for e in entries.flatten() {
                let p = e.path().join("blender.exe");
                if p.is_file() {
                    out.push(p)
                }
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|p| seen.insert(p.to_string_lossy().to_lowercase()));
    out
}
struct Visibility {
    pid: u32,
    show: bool,
    count: usize,
}
unsafe extern "system" fn enumerate(h: HWND, v: LPARAM) -> windows::core::BOOL {
    let ctx = &mut *(v.0 as *mut Visibility);
    let mut pid = 0;
    GetWindowThreadProcessId(h, Some(&mut pid));
    if pid == ctx.pid {
        let mut class = [0; 128];
        let n = GetClassNameW(h, &mut class);
        if String::from_utf16_lossy(&class[..n as usize])
            .to_lowercase()
            .contains("ghost_windowclass")
        {
            let _ = ShowWindowAsync(h, if ctx.show { SW_SHOW } else { SW_HIDE });
            ctx.count += 1;
        }
    }
    windows::core::BOOL(1)
}
pub fn visibility(pid: u32, show: bool) -> Result<usize> {
    let mut ctx = Visibility {
        pid,
        show,
        count: 0,
    };
    unsafe {
        EnumWindows(
            Some(enumerate),
            LPARAM((&mut ctx as *mut Visibility) as isize),
        )?;
    }
    ensure!(
        ctx.count > 0,
        "No graphics window for this Blender instance"
    );
    Ok(ctx.count)
}
pub struct Link {
    pub dir: PathBuf,
    pub id: String,
    pub instance: String,
    pub exe: PathBuf,
    pub child: Child,
    pub visible: bool,
    pub uncertain: bool,
    warming_shaders: bool,
}
impl Link {
    pub fn launch(
        home: &Path,
        id: &str,
        exe: &Path,
        script: &Path,
        original: &str,
    ) -> Result<Self> {
        ensure!(
            exe.is_absolute()
                && exe
                    .file_name()
                    .is_some_and(|n| n.eq_ignore_ascii_case("blender.exe"))
                && exe.is_file(),
            "Choose blender.exe"
        );
        let owner = home.join("owner.pid");
        if let Some(pid) = fs::read_to_string(&owner)
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
        {
            ensure!(
                executable(pid).is_none_or(|x| !x
                    .file_name()
                    .is_some_and(|n| n.eq_ignore_ascii_case("blender.exe"))),
                "This working copy is still open in Blender. Save and close the previous instance."
            );
        }
        let instance = new_id();
        let dir = home.join("sessions").join(&instance);
        let file = home.join("main.blend");
        for d in ["in", "out", "temp"] {
            fs::create_dir_all(dir.join(d))?;
        }
        let mut cmd = command(exe);
        if let Some(addon) = wb_agents::mcp_addon() {
            cmd.env("WB_MCP_ADDON",addon);
        }
        cmd.args([
            "--no-window-focus",
            "-p",
            "30",
            "30",
            "1600",
            "1000",
            "--factory-startup",
            "--disable-autoexec",
        ]);
        if file.exists() {
            cmd.arg(&file);
        }
        cmd.arg("--python")
            .arg(script)
            .arg("--")
            .arg(&dir)
            .arg(&instance)
            .arg(&file);
        if !original.is_empty() {
            cmd.arg(original);
        }
        let child = cmd
            .current_dir(&dir)
            .env("WB_HOST_PID", std::process::id().to_string())
            .env("TEMP", dir.join("temp"))
            .env("TMP", dir.join("temp"))
            // Blender's own startup lines and Python tracebacks can contain
            // private asset and user paths. Keep errors on the RPC channel.
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        fs::write(owner, child.id().to_string())?;
        let mut me = Self {
            dir,
            id: id.into(),
            instance,
            exe: exe.into(),
            child,
            visible: true,
            uncertain: false,
            warming_shaders: false,
        };
        let init = me.rpc_with(&new_id(), "state", json!({}), 60);
        if let Err(e) = init {
            if me.child.try_wait()?.is_none() {
                let _ = visibility(me.child.id(), true);
            }
            bail!("Blender startup failed: {e}. Check the Blender window and project binding.");
        }
        me.show(false)?;
        Ok(me)
    }
    pub fn show(&mut self, b: bool) -> Result<()> {
        ensure!(self.child.try_wait()?.is_none(), "Blender disconnected");
        visibility(self.child.id(), b)?;
        self.visible = b;
        Ok(())
    }
    pub fn rpc(&mut self, a: &str, v: V) -> Result<V> {
        // The first material/renderer redraw compiles shaders on Blender's UI
        // thread. Only the following state read may use the startup timeout.
        let warm = a == "shade" && matches!(v["shading"].as_str(), Some("MATERIAL" | "RENDERED"));
        let timeout = if a == "state" && !self.warming_shaders { 5 } else { 60 };
        let reply = self.rpc_with(&new_id(), a, v, timeout);
        if a == "state" || a == "shade" {
            self.warming_shaders = warm && reply.is_ok();
        }
        reply
    }
    pub fn rpc_with(&mut self, op: &str, action: &str, args: V, secs: u64) -> Result<V> {
        let input = self.dir.join("in").join(format!("{op}.json"));
        let output = self.dir.join("out").join(format!("{op}.json"));
        let packet = json!({"opId":op,"instance":self.instance,"action":action,"args":args});
        let tmp = input.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec(&packet)?)?;
        let start = Instant::now();
        loop {
            match fs::rename(&tmp, &input) {
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
                    && start.elapsed().as_millis() < 350 => {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                result => break result?,
            }
        }
        let mut first_reply = None;
        loop {
            if output.exists() {
                let seen = first_reply.get_or_insert_with(Instant::now);
                let contents = match fs::read(&output) {
                    Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
                        && seen.elapsed().as_millis() < 350 && start.elapsed().as_secs() < secs => {
                        std::thread::sleep(std::time::Duration::from_millis(2));
                        continue;
                    }
                    result => result?,
                };
                let data: V = serde_json::from_slice(&contents)?;
                let _ = fs::remove_file(output);
                ensure!(data["ok"] == true, "{}", data["error"]);
                return Ok(data["data"].clone());
            }
            if self.child.try_wait()?.is_some() {
                if action == "shutdown" {
                    return Ok(json!({}));
                }
                bail!("Blender disconnected")
            }
            ensure!(
                start.elapsed().as_secs() < secs,
                "Timeout {action}, operation {op}. Check scene before retry."
            );
            crate::framebus::wait_ready(&self.instance,2);
        }
    }
    pub fn close(&mut self, discard: bool) -> Result<()> {
        if self.child.try_wait()?.is_some() {
            return Ok(());
        }
        let state = self.rpc("state", json!({}))?;
        ensure!(
            discard || state["dirty"] != true,
            "Save or discard unsaved changes"
        );
        self.rpc("shutdown", json!({}))?;
        for _ in 0..100 {
            if self.child.try_wait()?.is_some() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        self.show(true)?;
        bail!("Blender is still running")
    }
}
impl Drop for Link {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = visibility(self.child.id(), true);
        }
    }
}
pub fn frame(dir: &Path, view: &str, generation: u32) -> Result<Vec<u8>> {
    use std::io::Read;
    ensure!(matches!(view, "scene" | "camera"), "Unknown viewport");
    if let Some(frame) = crate::framebus::read(dir, view, generation)? {
        return Ok(frame);
    }
    let mut file = match File::open(dir.join(format!("{view}.rgba"))) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e.into()),
    };
    let mut header = [0; crate::framebus::HEADER];
    file.read_exact(&mut header)?;
    let word = |i| u32::from_le_bytes(header[i..i + 4].try_into().unwrap());
    if word(0) <= generation {
        return Ok(vec![]);
    }
    ensure!(&header[16..20] == b"WB03", "Viewport protocol mismatch");
    ensure!(
        word(4) <= 16384 && word(8) <= 16384,
        "Invalid viewport dimensions"
    );
    let size = header.len() + word(4) as usize * word(8) as usize * 4;
    ensure!(
        size as u64 == file.metadata()?.len() && size <= 150_000_000,
        "Invalid frame"
    );
    let mut bytes = Vec::with_capacity(size);
    bytes.extend_from_slice(&header);
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}
