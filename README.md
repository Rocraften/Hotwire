# 🔥 Hotwire
Kernel written in Rust, providing hot-swapping of drivers, direct function calls, and unmatched memory safety.

## Building from source
Running (Requires Rust Nightly and QEMU)
```sh
cargo +nightly run
```

Debug (Requires Rust Nightly and QEMU)
```sh
cargo +nightly bootimage
```

Release (Requires Rust Nightly; does not require QEMU)
```sh
cargo +nightly bootimage --release
```
