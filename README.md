# SigmaOS-shell-config

SigmaOS component inspired by the corresponding SigmaOS repository.
See `docs/ARCHITECTURE.md` in the main SigmaOS repository.

## Structure

- `src/lib.rs` — library implementation
- `src/main.rs` — CLI entry point
- `docs/` — architecture, principles, testing, security docs
- `COMPONENT.toml` — component manifest
- `tools-sigmaos.sh` — interconnect helper

## License

GPL-3.0-or-later
## Documentation

Wiki documentation is available in the SigmaOS Wiki Staging repository:

- [SigmaOS Wiki Staging](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging#SigmaOS-shell-config) - Full Wiki documentation for all SigmaOS components


## Commands

```sh
usage: sigmaos-shell-config <command> [args]
commands:
  init                     write the default SigmaOS shell config
  show [file]              print config as TOML
  validate [file]          validate a config file
  module <name> <on|off>   enable/disable a bar module in the default config
  apply [dir]              apply config to a directory (default: user config dir)
  path                     show the default config path
```

Run `sigmaos-shell-config --help` (or with no arguments) for usage.

## See Also

Related SigmaOS **Desktop** repositories:

- [SigmaOS-shell](../SigmaOS-shell/README.md) — SigmaOS desktop shell
- [SigmaOS-deskland](../SigmaOS-deskland/README.md) — SigmaOS Deskland desktop environment
- [SigmaOS-hyprland-titlebars](../SigmaOS-hyprland-titlebars/README.md) — SigmaOS Hyprland titlebars
- [SigmaOS-sddm](../SigmaOS-sddm/README.md) — SigmaOS display manager theme & config
- [SigmaOS-ui](../SigmaOS-ui/README.md) — SigmaOS UI toolkit
- [SigmaOS-theme-registry](../SigmaOS-theme-registry/README.md) — SigmaOS theme registry
- [SigmaOS-theme-marketplace](../SigmaOS-theme-marketplace/README.md) — SigmaOS theme marketplace
- [SigmaOS-themes-loops](../SigmaOS-themes-loops/README.md) — SigmaOS animated theme loops
- [SigmaOS-themes-intros](../SigmaOS-themes-intros/README.md) — SigmaOS boot & login theme intros
