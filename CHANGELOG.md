# Changelog

All notable changes are documented here. The format follows [Conventional Commits](https://www.conventionalcommits.org/) and the version scheme is [Semantic Versioning](https://semver.org/).

## [1.3.2](https://github.com/khasky/emploidle/compare/v1.3.1...v1.3.2) (2026-12-08)


### Bug Fixes

* **activity:** move the cursor slower and settle between stops ([7ff36d8](https://github.com/khasky/emploidle/commit/7ff36d83f36770eb2d096f459678f4d1f9c82069))
* **activity:** shorten desktop stops to 1–2 minutes ([3b467fb](https://github.com/khasky/emploidle/commit/3b467fbbe488939bbc65f07c9a45c23563cf8f84))
* **browser:** read and switch Chrome tabs again ([418c142](https://github.com/khasky/emploidle/commit/418c142d5f0729e7f373c63dbe1f9f76e0dcd635))

## [1.3.1](https://github.com/khasky/emploidle/compare/v1.3.0...v1.3.1) (2026-12-05)


### Bug Fixes

* **activity:** keep browser stops through isolated failures and favor the browser ([bb97774](https://github.com/khasky/emploidle/commit/bb9777473239a29d0a95fe925184e76b22eaf5da))

## [1.3.0](https://github.com/khasky/emploidle/compare/v1.2.0...v1.3.0) (2026-12-05)


### Features

* **activity:** stay in each window for minutes and visit the desktop ([a38069b](https://github.com/khasky/emploidle/commit/a38069b0aa27faff14134f87d7e2733b118eee02))

## [1.2.0](https://github.com/khasky/emploidle/compare/v1.1.0...v1.2.0) (2026-12-05)


### Features

* **ui:** make the resume delay after user input configurable ([a78f5f2](https://github.com/khasky/emploidle/commit/a78f5f22fd63472ebc378cc2b59c24bc60d511af))


### Bug Fixes

* **activity:** keep running after interruptions and internal errors ([517fd1c](https://github.com/khasky/emploidle/commit/517fd1c37dc58c1e5f4fef9af6fa52c56c2caae6))

## [1.1.0](https://github.com/khasky/emploidle/compare/v1.0.5...v1.1.0) (2026-11-10)


### Features

* **ui:** replace Tauri with a native GPUI interface ([33a7b53](https://github.com/khasky/emploidle/commit/33a7b53c853a26c66e33a41faa2ae0a05d8f10b2))

## [1.0.5](https://github.com/khasky/emploidle/compare/v1.0.4...v1.0.5) (2026-11-01)


### Bug Fixes

* **activity:** review and scroll VS Code project files ([f372130](https://github.com/khasky/emploidle/commit/f372130ffedff6e893cd6baeb6deeef00b633861))

VS Code activity now expands Explorer folders and visits different unopened text files in each scenario. It scrolls inside the tabs it creates and closes them afterward, restoring existing tabs, previews, editor group selections and folder expansion states. The editor must already be running; ambiguous accessibility controls are skipped.

### Known limitations

* The complete native VS Code integration check remains unverified: its last run stopped because the test window could not be focused.
* During an in-page address change, a browser scroll command already sent through Windows UI Automation may finish after the transition. Preserving the new page's scroll position and read state is not guaranteed for this case.

## [1.0.4](https://github.com/khasky/emploidle/compare/v1.0.3...v1.0.4) (2026-11-01)


### Features

* **activity:** add weekday scheduling ([d1d45d5](https://github.com/khasky/emploidle/commit/d1d45d5c7f35d0178a732c1373367f27970e08ae))


### Bug Fixes

* **activity:** rotate complete app and tab scenarios ([7d2551b](https://github.com/khasky/emploidle/commit/7d2551b181401f09db24bc62a1d3b5f55e91aa70))

### Known limitations

* During an in-page address change, a browser scroll command already sent through Windows UI Automation may finish after the transition. Preserving the new page's scroll position and read state is not guaranteed for this case.

## [1.0.3](https://github.com/khasky/emploidle/compare/v1.0.2...v1.0.3) (2026-10-31)


### Features

* **activity:** add tray states and varied editor activity ([4fca777](https://github.com/khasky/emploidle/commit/4fca77724513b968ebaf6ef8298c28b63b2823d3))


### Bug Fixes

* **tray:** use fixed-size pixel chunks ([a435370](https://github.com/khasky/emploidle/commit/a435370a7f7826f1d763ab9a1ca3b9f9ac77f791))

## [1.0.2](https://github.com/khasky/emploidle/compare/v1.0.1...v1.0.2) (2026-10-31)


### Features

* automate desktop activity and simplify the interface ([18ffe4f](https://github.com/khasky/emploidle/commit/18ffe4f4167e4bfc980c133b081b9b78df17d988))
* **tauri:** add signed application updates ([6e57b7f](https://github.com/khasky/emploidle/commit/6e57b7facf185910c14efc9b7a2c237f95de17f8))
* **ui:** add the Emploidle application icon ([68bc94f](https://github.com/khasky/emploidle/commit/68bc94f609c58956121bc7c12d9a5ff08b27d8b0))


### Bug Fixes

* **ui:** fill square application and tray icons ([0ed18e3](https://github.com/khasky/emploidle/commit/0ed18e3659ac8c4c7520044db678c35caf94cad8))

## [1.0.1](https://github.com/khasky/emploidle/compare/v1.0.0...v1.0.1) (2026-10-31)


### Features

* **activity:** add scenarios and daily schedules ([e2baaa5](https://github.com/khasky/emploidle/commit/e2baaa541829e6236655348f8ef55c247f56454e))


### Bug Fixes

* **activity:** pause while mouse buttons are held ([19397dc](https://github.com/khasky/emploidle/commit/19397dccfa028905f57b0c2ad9bbce45c2d189e5))
* **activity:** skip inactive reading windows ([dda66d4](https://github.com/khasky/emploidle/commit/dda66d4cd9c02aa9a8250403c6d9e156bfdfe229))
* **platform:** retain AppImage path for startup ([e90d2f3](https://github.com/khasky/emploidle/commit/e90d2f3749c9bf41cb5f969851e16d33633c122e))

## 1.0.0 (2026-10-30)


### Features

* add initial version ([421eea3](https://github.com/khasky/emploidle/commit/421eea3072b70ff95a9c42308262101376c0920c))
