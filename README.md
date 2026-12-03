# 🔥 Hotwire
Kernel written in Rust, providing in place loading of drivers, direct function calls, and unmatched memory safety.

## How to create the image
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
