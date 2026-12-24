1. Install Rust following [the official instructions](https://rust-lang.org/tools/install/).
   After installing Rust, run the following command in the project root to verify it is working as expected.
   ```bash
   rustup show
   ```
   `rustup show` reads the `./rust-toolchain.toml` file and installs the correct Rust toolchain and components for this
   project.
2. Install [just](https://github.com/casey/just) which is a handy way to run project-specific commands.
   ```bash
   cargo install just
   ```
3. Run `just ready` to verify that the project builds and runs correctly. Run this command before creating a PR to ensure
   that CI will pass.
