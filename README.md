# Ellipsus Rich Presence Daemon

This project should have everything needed to have Discord's rich presence with your current Ellipsus work:

- A [userscript](ellipsus.user.js) to scrape the chapter name, folder name and word count from Ellipsus (tested in Violentmonkey).
- A Rust daemon that receives data from the userscript, keeps track of all Ellipsus tabs, and decides which one is the active one.
- A [very basic and bare-bones Discord IPC crate](foxy_discord_rich_presence/) to actually talk to Discord.

> [!NOTE]
> This project is educational. I'm new to Rust, and this was my first time using tokio :) So it's probably really inefficient.

> [!NOTE]
> This project supports only Ellipsus on the web. The new Ellipsus desktop application isn't supported, sadly.

## How to run

> [!WARNING]
> The steps below are likely to change. Especially the way to configure the daemon: a `config.toml` will probably be the way to set things up pretty soon!

Before you can use this script, you should create an application in Discord Developer Portal. You'll find the application ID in the application's "General Information" tab.

- Install the userscript in Violentmonkey (I imagine it can work in Greasemonkey as-is or with small modifications).
- Launch the daemon (`cargo run --release`).
- If the `config.toml` isn't at the expected place (config dir), then the daemon will create the toml for you with default values. If that's the case, you should open the file (the daemon will show the path to it) and set the `application_id` variable in `[discord]` with your Discord application ID.
- Open Ellipsus tabs normally and work on them. You should have rich presence as soon as you have at least one tab with a document open.

Port 1969 is hardcoded on the userscript for the POST, and `axum` listens to `127.0.0.1:1969` by default. The port and the IP address can be both set in `config.toml`.

## Wishlist

Things I'll be working on before the final release:
- [x] Finalize the Discord rich presence crate.
- [x] Make the daemon use the rich presence crate.
- [ ] Have a tray icon, hopefully using our own crate :)
  - [ ] Linux
  - [ ] Windows
  - [ ] macOS
- [ ] Implement a task to reply to Discord's PINGs frames with PONGs
- [ ] Properly validate `SET_ACTIVITY`'s response (`evt` + `nonce`).
  - [ ] Create generic struct for responses
- [ ] Figure out why sometimes an open tab gets unregistered (and re-registered).
- [ ] Read `config.toml`, which should have:
  - [x] A setting for the port the server should listen on
  - [x] The application ID
  - [x] ... actually quite a few customizations that weren't planned :)
  - [ ] An optional setting for the buttons (text + URL)
- [ ] Stop userscript from rebuilding the folder and document history every time it tries to send an update.
  - [ ] Just rebuild the `Y.doc` when the local storage entry count change?

## Affiliation

This project isn't affiliated with either Discord or Ellipsus in any way, shape, or form. This was just a pet project to learn more Rust and to show the little writings I've been working on recently.

## License

Licensed under GPL-3.0-or-later (see [COPYING](COPYING)).
