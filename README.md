# osekai-scripts

Command line executable to gather [osu!](https://osu.ppy.sh/) data like medals, users, and badges.

## Local medal export

The export command does **not** need osu! API credentials or an Osekai/MySQL database:

```sh
cargo build --release
./target/release/osekai-scripts export-medals
```

It creates:

- `medals.json` — every scraped medal field
- `medals.sql` — a MySQL-compatible table plus insert statements

Custom output paths:

```sh
./target/release/osekai-scripts export-medals --json osu-medals.json --sql osu-medals.sql
```

Import the SQL file into a MySQL/MariaDB database:

```sh
mysql -u YOUR_USER -p YOUR_DATABASE < medals.sql
```

The executable fetches osu!'s public user page, reads its embedded achievement data, and writes local files. This command never opens or modifies an Osekai database.

## Normal Osekai tasks

The original setup and task behavior remain available. Copy `.env.example` to `.env` and fill in an Osekai database URL and osu! credentials before running normal tasks.

## Arguments

- `export-medals --json <PATH> --sql <PATH>`: Export medals locally.
- `--task <medal|ranking|badge|rarity|full|default>`: Run normal tasks once.
- `--interval <HOURS>`: Interval for scheduled tasks.
- `--extra <USER_ID>`: Additional osu! user ID.
