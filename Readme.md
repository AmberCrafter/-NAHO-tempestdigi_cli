# tempestdigi CLI tool
Simple tool uses for uploading the observation data into tempestdigi database.


## How to build

```bash
cargo build --release
# And the executable file locate at "./target/release/tempestdigi_cli"

# Setup executable permission
chmod +x ./tempestdigi_cli
```


## How to use

```bash
# first time use
./tempestdigi_cli init

# Setup the account and password
./tempestdigi_cli config --account xxxx --password xxxx

# Upload the data
./tempestdigi_cli add --data '{"key": value}'
```

## TODO
 - [ ] Remove all unwrap(), expect()
