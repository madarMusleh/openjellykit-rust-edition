# Install and Uninstall

## Install

1. Download the `OpenJellyKit-Windows-x64.zip` portable archive from the release or build it with `BUILDING.md`.
2. Extract it to a folder you own, such as `%LOCALAPPDATA%\Programs\OpenJellyKit`.
3. Run `OpenJellyKit.exe` from that folder.

This portable edition does not require administrator access, create a Windows service, or register file associations. Its processing tools do not need an internet connection. The saved theme preference is kept in `%APPDATA%\OpenJellyKit\settings.toml`.

## Uninstall

1. Close OpenJellyKit.
2. Delete the folder where you extracted `OpenJellyKit.exe`.
3. To remove the saved theme preference too, delete `%APPDATA%\OpenJellyKit\settings.toml` and its now-empty `OpenJellyKit` folder.

No user documents are stored by this app. Files selected in the tools remain at their original locations.
