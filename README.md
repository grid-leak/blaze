# blaze
![Status](https://img.shields.io/badge/Status-Beta-yellowgreen?style=flat-square)
![License](https://img.shields.io/badge/License-AGPL--3.0-blue?style=flat-square)

This project emulates authentication, initial client configuration and routing, session management and association list services (commonly known as the Blaze server/framework) of the Mirror's Edge Catalyst server stack. It communicates using EA's proprietary TDF format over TCP. Following EA's server shutdown, this project acts as a core backbone in restoring multiplayer functionality and routing clients to the custom gateway

## Supported Features
- [x] User Sessions
- [x] Client Configuration
- [x] Keep Alive
- [ ] New UGC notifications
- [ ] New record notifications
- [ ] Real-time Player Tag updates
- [ ] Friend Lists

## Prerequisites
- Rust toolchain (2024 edition)
- Discord application for OAuth authentication
- PostgreSQL database

## Configuration
Configure the Blaze server using the following environment variables in your `.env` file:

| Variable | Example | Description |
|---|---|---|
| `PORT` | `25565` | TCP Port number the Blaze server listens on |
| `DATABASE_URL` | `postgres://user:password@localhost:5432/blaze` | PostgreSQL connection string |
| `GATEWAY_API_URL` | `http://localhost:3000` | URL of the web gateway API |
| `ENGAGEMENT_API_URL` | `http://localhost:42230` | URL of the engagement manager API |
| `GATEWAY_CLIENT_ID` | `MirrorsEdgeCatalyst-SERVER-PC` | Client identifier for gateway session generation |
| `DISCORD_CLIENT_ID` | `1266123618753052784` | Discord application client ID for OAuth |

## Running
> Upon startup, the server automatically connects to the database via SeaORM.

### Via cargo:
```bash
cargo run --release
```

### Via Docker:
```bash
docker build -t pamplona-blaze .
# Match the port mapping to the PORT defined in your .env
docker run -p 25565:25565 --env-file .env pamplona-blaze
```

## Connecting
Please refer to the [grid-leak organization README](https://github.com/grid-leak) for detailed client patching, connection setup, and launcher instructions.

## Meta
### Credits
- [WarrantyVoider](https://github.com/zeroKilo) - creating a public Blaze emulator and sharing info on TDF, help with dumping and reversing the game
- [jacobtread](https://github.com/jacobtread) - creating [PocketRelay](https://github.com/PocketRelay) and [tdf crate](https://docs.rs/tdf/latest/tdf/), the backbone of this project 
- [Loomeh](https://github.com/Loomeh) and [CodeNameMeteor](https://github.com/CodeNameMeteor) - capturing Blaze packets
- [wagwan piffting blud](https://github.com/wagwan-piffting-blud) - prototyped [Rust port](https://gitea.wagspuzzle.space/wagwan-piffting-blud/pamplona-future-rust/) of [pamplona-future](https://github.com/ploxxxy/pamplona-future), helping identify a [critical roadblock](https://youtu.be/uDY9DJ6B0xM)
- The [Beat Revival](https://beatrevival.me) team - creating the initiative, capturing packets, community updates, scraping the servers

### Legal Disclaimer
This is a free, open-source research and preservation project. It is not affiliated with, endorsed by, or connected to Electronic Arts (EA), DICE, or any of their associated entities

* **No Copyrighted Material:** This repository does not contain, distribute, or host any copyrighted assets, binaries, or game files from *Mirror's Edge Catalyst*. It is a clean-room implementation based entirely on network analysis
* **Non-Commercial:** This software is distributed strictly free of charge for historical preservation and educational purposes. No monetization, donations, or commercial transactions are accepted
* **Trademarks:** All product names, logos, and brands are property of their respective owners. Their use here is solely for compatibility identification purposes

### License
This project is licensed under the GNU Affero General Public License v3.0 - see the [LICENSE](LICENSE) file for details