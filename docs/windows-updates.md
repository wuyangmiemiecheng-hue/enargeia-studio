# Checking for a Windows update

[Installation and checksum steps](quickstart.md) · [Official releases](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [Data handling](data-handling.md)

## Check the current release

Open **Settings → About → Check for updates**. The default build contacts the [GitHub Releases API](https://api.github.com/repos/wuyangmiemiecheng-hue/enargeia-studio/releases/latest) only when requested. It reads the latest published stable release for this repository. The check uses no account token, project path, scene or conversation.

| Result | Next step |
|---|---|
| A newer stable version is ready | Select **Open release page**. Compare the tag, installer and checksum with the release notes. |
| The latest available release is the same version or older | Continue using the installed version. A development build can be ahead of the release. |
| An asset is missing or the response is invalid | Wait for the maintainer to finish publishing, then check again. Avoid third-party mirrors. |
| The request failed | Check connectivity and proxy settings. Wait before retrying a rate-limited request. You can open the official releases page separately. |

The desktop checks metadata for an installer and its checksum file. You still need to [verify the download](quickstart.md), read the publisher information and run the installer yourself. The default channel does not download or execute an installer.

## Maintainers

Use a stable tag such as `v1.1.0`. Upload `Enargeia_1.1.0_x64-setup.exe` and `Enargeia_1.1.0_x64-setup.exe.sha256` before publishing the draft. Compute the hash after any signing step. Confirm that the published release is the repository's latest stable release. Keep both assets available.

Leave `WB_UPDATE_ENDPOINT` and `WB_UPDATE_PUBKEY` unset for the public build. The separately configured [signed updater](https://v2.tauri.app/plugin/updater/) requires its own compatible manifest, key and signed artifacts. A GitHub release metadata response cannot be used as that manifest. See the [source](../packages/updater/src/github.rs) and [Windows build guide](build.md).
