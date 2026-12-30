//! Private length-prefixed worker transport for local text and screenshot requests.
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{Child, ChildStdout, Command, Stdio},
    sync::mpsc,
    time::Duration,
};

pub(crate) type Slot = std::sync::Arc<std::sync::Mutex<Option<Worker>>>;

pub(crate) struct Worker {
    child: Child,
    output: Option<BufReader<ChildStdout>>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Worker {
    pub(crate) fn start(script: &'static str) -> Result<Self, &'static str> {
        // Only the development checkout supplies the interpreter and local models.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut cmd = Command::new(root.join(".venv/Scripts/python.exe"));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
        let mut child = cmd
            .args(["-I", "-B", "-u"])
            .arg(root.join("worker").join(script))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "setup")?;
        let output = Some(BufReader::new(child.stdout.take().unwrap()));
        Ok(Self { child, output })
    }

    // A zero-length frame loads the worker without providing user data.
    // Only cache a worker that acknowledged readiness. A failed preload
    // leaves the ordinary on-demand path available for the next scan.
    pub(crate) fn preload(slot: &std::sync::Mutex<Option<Self>>, script: &'static str) {
        let Ok(mut slot) = slot.lock() else { return };
        // A text-only worker may need OCR after a switch to Performance.
        if let Some(mut worker) = slot.take() {
            if let Ok(true) = worker.request::<bool>(Vec::new(), 20) {
                *slot = Some(worker);
                return;
            }
        }
        if let Ok(mut worker) = Self::start(script) {
            if let Ok(true) = worker.request::<bool>(Vec::new(), 20) {
                *slot = Some(worker);
            }
        }
    }

    pub(crate) fn request<T: serde::de::DeserializeOwned>(
        &mut self,
        data: Vec<u8>,
        timeout: u64,
    ) -> Result<T, &'static str> {
        // Move pipes to a thread so even a stalled write can be interrupted.
        let mut input = self.child.stdin.take().ok_or("pipe")?;
        let mut output = self.output.take().ok_or("pipe")?;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut reply = String::new();
            let result = input
                .write_all(&(data.len() as u32).to_le_bytes())
                .and_then(|_| input.write_all(&data))
                .and_then(|_| output.by_ref().take(16_000_000).read_line(&mut reply));
            if result.is_ok() && reply.ends_with('\n') {
                let _ = tx.send((input, output, reply));
            }
        });
        let (input, output, line) = rx
            .recv_timeout(Duration::from_secs(timeout))
            .map_err(|_| "worker")?;
        self.child.stdin = Some(input);
        self.output = Some(output);
        serde_json::from_str(&line).map_err(|_| "reply")
    }
}
