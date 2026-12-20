use std::process::Command;

fn main() {
    // ruleid: maalah-core-no-process
    let _ = std::process::Command::new("ls");
    // ruleid: maalah-core-no-process
    let _ = Command::new("ls");
    // ruleid: maalah-core-no-network
    let _ = std::net::TcpStream::connect("127.0.0.1:80");
    // ruleid: maalah-core-no-env-or-home
    let _ = std::env::var("HOME");
    // ok: maalah-core-no-env-or-home
    let _ = std::path::PathBuf::from("modules");
}
