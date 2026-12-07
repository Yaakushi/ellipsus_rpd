# Ellipsus Rich Presence Daemon

> [!WARNING]
> This project is still a work in progress and still isn't generating activity on Discord.

This project should have everything needed to have Discord's rich presence with your current Ellipsus work:

- A [userscript](ellipsus.user.js) to scrape the chapter name, folder name and word count from Ellipsus (tested in Violentmonkey).
- A Rust daemon that receives data from the userscript, keeps track of all Ellipsus tabs, and decides which one is the active one.
- A [very basic and bare-bones Discord IPC crate](foxy_discord_rich_presence/) to actually talk to Discord.

> [!NOTE]
> This project is educational. I'm new to Rust, and this was my first time using tokio :) So it's probably really inefficient.

## How to run

- Install the userscript in Violentmonkey (I imagine it can work in Greasemonkey as-is or with small modifications).
- (Probably configure your `config.toml` file with your Discord application ID)
- Launch the daemon (`cargo run --release`).
- Open Ellipsus tabs normally and work on them. You should have rich presence. (not right now, not fully implemented)

## Wishlist

Things I'll be working on before the final release:
- [ ] Finalize the Discord rich presence crate.
- [ ] Make the daemon use the rich presence crate.
- [ ] Read `config.toml`, which should have:
  - [ ] The application ID
  - [ ] An option to toggle whether the folder name is displayed on Discord.

## Affiliation

This project isn't affiliated with either Discord or Ellipsus in any way, shape, or form. This was just a pet project to learn more Rust and to show the little writings I've been working on recently.

## License

Licensed under GPL-3.0-or-later (see [COPYING](COPYING)).
