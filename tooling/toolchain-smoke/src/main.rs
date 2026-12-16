const _: () = {
    assert!(
        cfg!(all(
            target_arch = "x86_64",
            target_os = "windows",
            target_env = "msvc"
        )),
        "capri-toolchain-smoke requires x86_64-pc-windows-msvc"
    );
};

fn main() {
    println!(
        "Capri Windows toolchain smoke: {} {} {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        env!("CARGO_PKG_VERSION")
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn package_identity_is_the_toolchain_smoke() {
        assert_eq!(env!("CARGO_PKG_NAME"), "capri-toolchain-smoke");
    }
}
