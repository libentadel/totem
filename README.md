#  totem

*Is this still reality?*

In *Inception*, a totem tells you whether you're dreaming.
This one tells you whether your files changed.

## Usage

```bash
cargo run -- spin <dir>    # remember reality
cargo run -- check <dir>   # test it
```

- **The top fell.** You're awake: nothing changed.
- **Still spinning.** You're dreaming: files were added, edited or deleted.

Built in Rust with SHA-256.

> Fan project, not affiliated with the film.
