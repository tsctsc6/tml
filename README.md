# TML

TML is a music library management system, using Domain-Driven Design.

## Usage

Dependencies:

- Database: Postgres 18
- Meilisearch

Before start tml, you need to create an empty database, and write the config.toml file(you can refer to config.example.toml).

### Application directories (XDG)

TML follows the [XDG Base Directory Specification](https://specifications.freedesktop.org/basedir-spec/latest/) on Linux, and the platform-native conventions on macOS and Windows.

| Directory | Purpose |
| :--: | :--: |
| `config` | Configuration files (`config.toml`) |
| `data` | Persistent data (database files, caches that should survive restarts) |
| `cache` | Ephemeral cache (can be safely deleted at any time) |
| `log` | Daily rolling log files |

**Debug builds** use portable mode: all directories are placed under a `runtime_data/` folder relative to the current working directory.

**Release builds** use standard XDG/platform paths:

| Platform | Base path |
| :--: | :--: |
| Linux | `~/.config/tsctsc6/tml/`, `~/.local/share/tsctsc6/tml/`, `~/.cache/tsctsc6/tml/` |
| macOS | `~/Library/Application Support/tsctsc6/tml/`, `~/Library/Caches/tsctsc6/tml/` |
| Windows | `%APPDATA%\tsctsc6\tml\`, `%LOCALAPPDATA%\tsctsc6\tml\` |

You can query any directory path at runtime:

```shell
tml_webapi dir config   # Print config directory path
tml_webapi dir data     # Print data directory path
tml_webapi dir cache    # Print cache directory path
tml_webapi dir log      # Print log directory path
```

The `config.toml` file is looked up in the config directory first, then falls back to the current working directory.

### Initialize an administrator account

```shell
tml_webapi manage init-admin -u <username>
```

Then enter password.

### Manage your music

Visit <listening_address> in browser, login, and you can manage normal users.

Create a _storage_, the `path` is the path of the machine where x is located.

Create a _job_, job_type is scan_incremental, fill the `storage_id` . Then, tml will scan the path of the storage, and record the metadata of music file (now only support mp3 and flac).

Now your music information are recorded.

### OpenAPI

Export `openapi.json` locally via CLI (works in both debug and release builds without database/Meilisearch):

```shell
tml_webapi export-openapi -o openapi.json
```

In debug builds (`cargo run -- start`), the OpenAPI specification is also served at `GET /api/openapi.json`.

## Documents

### Basic Design

Ubiquitous Language:

- Storage: A folder with many audio files.
- Job: Background task, including scan storage, manage Meilisearch index.
- MusicInfo: Metadata of audio file, including path, storage, title, etc.
- Admin: People who manage the system, they can create, update, read, delete the storage, music, job, normal user.
- Normal user: People who listening the music, they can have some music lists and they can get file stream from system.

AggregateRoots and entities:

- authentication
  - user
  - role
  - user_role
- management
  - job
  - storage
- application
  - music_info
  - music_info
  - music_info_music_info

### Architecture

```mermaid
---
title: Architecture
---
flowchart TD
    A[Rust, WebApi]
    B[Postgres, Reliable data source]
    C[MeiliSearch, Full text search support]

    A --- B
    A --- C
```

```mermaid
---
title: Simplified ER diagram
---
erDiagram
    Users ||--|{ MusicList : ""
    MusicInfo }|--|{ MusicList : ""
    Storage ||--|{ MusicInfo : ""

    style MusicList fill:#fff666
    style MusicInfo fill:#fff666
    style Album fill:#fff666
    style Artist fill:#fff666

    Users }|--|{ Roles : ""

    style Roles fill:#ff99ff
    style Users fill:#ff99ff

    Job }|--|| Users : ""
    Storage
```

```mermaid
---
title: "Code organization structure: Clean Architecture"
---
flowchart TD
    A[webapi]
    B[infrastructure]
    C[application]
    D[domain]

    A --> B
    B --> C
    C --> D
```

### Technology details

- Rust 1.95.0 or later
- Database: PostgresSQL 18
- ORM: sea-orm

Clean Architecture, in one word: application layer and domain layer define and call `trait`, infrastructure layer implement `trait`, webapi layer inject the implemented `trait` into application layer, and define data entry and exit points.

#### Authentication

Use JWT. However, original JWTs cannot be revoked by the server. Therefore I add `security_stamp` in JWT and database(user entity), and check it when jwt verification. To avoid frequent database reads, I add memory cache and use _Cache-Aside Pattern_.

`security_stamp` will be changed when user data changed.

#### MusicInfo design

There are 2 conditions must be met:

- Database batch insert.
- After the audio location changed, just update the path. In other words, we should identify audio what ever where it is.

To satisfy the first condition, the `MusicInfo` should be one entity, with artist, album title.

To satisfy the second condition, the primary key of `MusicInfo` is some hash value. I choose 128 bit hash value, and use `Vec<u8>` as rust type and `bytea` as database column type. The hash algorithm use xxhash3-128, because there no security issue and it is a modren hash algorithm. The hash input is json of "title, artists, album, track_number, sample_rate, channels, bit_depth, bitrate"

However, the hash value is random, this is not friendly for B-Tree index. Therefore, I use `ALTER INDEX pkey SET (fillfactor = 80)` and `REINDEX INDEX CONCURRENTLY` after insert.
