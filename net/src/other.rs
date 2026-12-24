//! What the mod needs of the network where there is no WinHTTP.

use std::io::{Read, Write};
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{Context, Result, bail};

fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::Agent::config_builder()
            .https_only(true)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_global(Some(Duration::from_secs(300)))
            .user_agent("MapaDoFalkz")
            .build()
            .into()
    })
}

/// Whether the server was never reached (no name, no connection, no answer in time).
pub fn unreachable(err: &anyhow::Error) -> bool {
    err.chain().any(|e| {
        e.downcast_ref::<ureq::Error>().is_some_and(|e| {
            matches!(e, ureq::Error::HostNotFound | ureq::Error::ConnectionFailed | ureq::Error::Timeout(_) | ureq::Error::Io(_) | ureq::Error::Tls(_) | ureq::Error::Rustls(_))
        })
    })
}

fn get(url: &str) -> Result<ureq::http::Response<ureq::Body>> {
    agent().get(url).call().with_context(|| format!("asking for {url}"))
}

/// `url` into `out` (made as `<out>.part`, renamed when complete).
pub fn download(url: &str, out: &Path, mut progress: impl FnMut(u64, Option<u64>)) -> Result<()> {
    let mut answer = get(url)?;
    let total = answer.body().content_length();
    let mut from = answer.body_mut().as_reader();
    let part = out.with_extension(out.extension().map_or("part".to_owned(), |e| format!("{}.part", e.to_string_lossy())));
    let mut file = std::fs::File::create(&part).with_context(|| format!("creating {}", part.display()))?;
    let (mut buf, mut done) = (vec![0u8; 1 << 16], 0u64);
    loop {
        let n = from.read(&mut buf).with_context(|| format!("reading {url}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])?;
        done += n as u64;
        progress(done, total);
    }
    if total.is_some_and(|t| t != done) {
        bail!("{url} ended early");
    }
    file.flush()?;
    drop(file);
    std::fs::rename(&part, out)?;
    Ok(())
}

/// The text at `url`, 32 MB at most.
pub fn text(url: &str) -> Result<String> {
    let mut out = Vec::new();
    get(url)?.body_mut().as_reader().take(32 << 20).read_to_end(&mut out).with_context(|| format!("reading {url}"))?;
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// The SHA-256 of `path`, as 64 upper-case hex digits.
pub fn sha256_file(path: &Path) -> Result<String> {
    use sha2::Digest;
    let mut hash = sha2::Sha256::new();
    std::io::copy(&mut std::fs::File::open(path)?, &mut hash)?;
    Ok(hash.finalize().iter().map(|b| format!("{b:02X}")).collect())
}
