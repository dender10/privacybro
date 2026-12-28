//! Private length-prefixed worker transport shared by two separate processes.
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{Child, ChildStdout, Command, Stdio},
    sync::mpsc,
    time::Duration,
};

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
