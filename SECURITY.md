# Security

Please report a security problem in private, not in an issue:
[report it here](https://github.com/Redwan002117/swell/security/advisories/new). Only the maintainers can read it. Without a GitHub account, write to
[redwan@bohuvuj.com](mailto:redwan@bohuvuj.com). Say what
you did, what happened, and which version of Windows and Swell you have. You get an answer as soon as possible, and
credit in the release that fixes it if you want that.

Only the newest release gets fixes.

## What Swell does and doesn't do

- It never connects to the internet, and it has no updater, account or tracking.
- It runs with your normal rights. It never asks to run as administrator.
- It writes only to the registry of your own account: `Software\Swell` for the volumes it remembers and your choices, and
  one entry in `Run` if it starts with Windows.
- It loads the libraries of Windows only from the system folder.
