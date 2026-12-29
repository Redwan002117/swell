# Security

Please report a security problem in private, not in an issue:
[report it here](https://github.com/Redwan002117/swell/security/advisories/new). Only the maintainers can read it. Without a GitHub account, write to
[redwan@bohuvuj.com](mailto:redwan@bohuvuj.com). Say what
you did, what happened, and which version of Windows and Swell you have. You get an answer as soon as possible, and
credit in the release that fixes it if you want that.

Only the newest release gets fixes.

## What Swell does and doesn't do

- It has no account and no tracking. The only thing it asks the internet for is a newer version of itself: a small file from
  the releases on GitHub, 40 seconds after the start and then every six hours. You can turn that off in the settings.
  "See what is new" opens the changelog on swell.bohuvuj.com in your browser, only when you click it.
- It installs an update only after your click, and only if it is signed with our key. The public half is
  `assets/update.key`; the file `swell.update` of each release holds the version, the size, the SHA-256 and the signature.
- It runs with your normal rights. It never asks to run as administrator.
- It writes only to the registry of your own account: `Software\Swell` for the volumes it remembers and your settings, and
  one entry in `Run` if it starts with Windows.
- If you let it install itself, it also writes a copy to `%LOCALAPPDATA%\Programs\Swell`, a line in your Start menu and its entry
  in "Installed apps". Removing it there deletes all of this, and the volumes it remembers.
- If you choose a shortcut, it asks Windows to report only those keys. It does not listen to the keyboard otherwise.
- It loads the libraries of Windows only from the system folder.
