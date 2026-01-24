# mbox-extract

## Help
```
mbox-extract 0.2.0
Created by:
Paul Sajna <hello@paulsajna.com>

Extracts a mailbox text format file to individual text files per-message, with attachments

Usage: mbox-extract <MBOX_PATH> <OUTPUT_DIR> <FORMAT>

Arguments:
  <MBOX_PATH>
          Path to mailbox text format input file

  <OUTPUT_DIR>
          Path to output directory

  <FORMAT>
          Output format

          Possible values:
          - text: Text body only
          - html: HTML body only
          - raw:  Entire message with all heaaders

Options:
  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
```

## Example Usage
```sh
# From Cargo
RUST_LOG=debug cargo run --release -- ./testdata/gmail.mbox ./out raw
# From executable
RUST_LOG=debug mbox-extract ./testdata/gmail.mbox ./out raw
```

other [log levels](https://docs.rs/log/latest/log/enum.Level.html) may be passed to `RUST_LOG` for less verbose output.
other output formats may be used to select different parts of the email.

Currently only debug and info are used.

### Logging to file
```
RUST_LOG=info ./target/release/mbox-extract  ./testdata/gmail.mbox ./out text 2>&1 | tee  log.txt
```
other [log levels](https://docs.rs/log/latest/log/enum.Level.html) may be passed to `RUST_LOG` for more verbose output.
other output formats may be used to select different parts of the email.
