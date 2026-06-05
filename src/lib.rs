#[cfg(test)]
mod tests {
    use std::thread::sleep;
    use std::time::Duration;

    #[test]
    fn deliberately_hangs() {
        // 600s > the 300s in-container watchdog (TIMEOUT_N) — trips test_timeout
        sleep(Duration::from_secs(600));
    }
}
