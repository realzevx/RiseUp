# RiseUp (Beta): setup, testing and limits

A Windows app with daily motivation, habits and streaks, a weekly workout plan,
nutrition targets, a weight chart and an adult-site blocker.

## 1. Install Rust (once)

1. Download `rustup-init.exe` from https://rustup.rs and run it.
2. If it offers to install the Visual Studio C++ Build Tools, accept.
3. Close and reopen your terminal, then check with `cargo --version`.

## Firebase setup (once)

1. Open https://console.firebase.google.com and choose the project `riseup-11dde`.
2. Go to Authentication, press "Get started" if shown.
3. Under Sign-in method, enable **Email/Password** and save.

The app calls Firebase's REST API, because the JavaScript SDK only runs in web
pages. Analytics is not included.

The Firebase web API key is intentionally not stored in the source code. Set it
on your development machine before running the app. In PowerShell, run:

    setx RISEUP_FIREBASE_API_KEY "YOUR_FIREBASE_WEB_API_KEY"

Open a new terminal after running `setx`. The app reads this environment
variable at runtime. Without it, Firebase authentication requests will fail.

### Leaderboard (Firestore)

1. In the console, open Firestore Database and press "Create database". Keep the
   database name `(default)` and choose **production mode**.
2. Open the **Rules** tab, replace everything with the contents of
   `firestore.rules`, and press Publish. If this project already has rules for
   other things, merge them instead of replacing.

## 2. Run

Unzip, open PowerShell in the `riseup` folder (the one with `Cargo.toml`):

    cargo test
    cargo run --release

The first build downloads libraries and takes a few minutes.
The app file is `target\release\riseup.exe`. Put it somewhere permanent.

## 3. Test checklist

Sign in
- [ ] "Create an account" with your email. It appears under Authentication > Users.
- [ ] Sign out, then try a wrong password: you see "Wrong email or password."
- [ ] Sign in, close, reopen: you are still signed in.
- [ ] "Forgot password?" sends an email (check spam).
- [ ] Turn Wi-Fi off and reopen while signed in: the app still opens.

Profile, leaderboard and settings
- [ ] Profile: set a nickname. Tick habits and watch points and badges change.
- [ ] Leaderboard: press Join. Your row appears. "Leave leaderboard" removes it.
- [ ] A second account sees the first one's row.
- [ ] Settings: change colour, size and "Reduce motion"; reopen to check they stay.
- [ ] Change your password, sign out, sign in with the new one.
- [ ] Delete a throwaway account and check it is gone from Authentication > Users.

Animations
- [ ] Today shows a moving figure that changes exercise every 8 seconds.
- [ ] On Workout, "Show me" switches the figure to that exercise.

Today
- [ ] The quote changes about every 12 seconds with a fade.
- [ ] Tick 4 habits: the ring animates and the streak shows 1.
- [ ] Close and reopen: the ticks are still there.

Workout
- [ ] Each day button shows its own plan. Only today's can be ticked.
- [ ] The 90 second rest timer counts down.

Nutrition
- [ ] Moving the sliders changes the numbers smoothly.
- [ ] Set age to 16: calorie numbers disappear.
- [ ] "Save today's weight" works. The chart needs two different days.

Blocker, practice run first (does not touch your real system file or DNS)

    Copy-Item C:\Windows\System32\drivers\etc\hosts $env:TEMP\hosts-test
    $env:RISEUP_HOSTS="$env:TEMP\hosts-test"
    .\target\release\riseup.exe --block example.com | Out-Null
    Select-String example.com $env:TEMP\hosts-test
    .\target\release\riseup.exe --unblock | Out-Null
    Select-String example.com $env:TEMP\hosts-test   # should print nothing
    Remove-Item Env:RISEUP_HOSTS

Blocker, real test
- [ ] Add `example.com`, press "Turn protection on", accept the Windows prompt.
- [ ] Close the browser fully, reopen it: example.com should not load.
- [ ] In PowerShell, `Get-DnsClientServerAddress` lists 1.1.1.3 on your adapter.
- [ ] "I want to turn it off": wait 60 s, type the sentence, press "Turn off".
- [ ] example.com loads again. Press "Remove" next to it.

## Blocker limits

- In your browser settings, turn OFF "Secure DNS" / "DNS over HTTPS", or the
  browser may skip the filter.
- VPNs, proxies, Tor or an administrator can get around it. It is a speed bump
  that helps your decision, not a wall.
- A new network adapter or VPN may need "Update protection" again.
- Turning it off sets DNS back to automatic. If you had set your own DNS
  servers, note them first (`Get-DnsClientServerAddress`).
- A backup of the original file is kept as `hosts.riseup-backup` next to it.
- If antivirus blocks the change, the app reports failure. Do not disable your
  antivirus; check its protection history instead.

For stronger protection, ask someone you trust to hold the administrator
password, and use a normal (non-admin) account day to day.

## Accounts: what is stored

- Joining the leaderboard is optional. It shares a nickname, points and streak
  with signed-in users. Points are calculated by the app, so a determined person
  could fake theirs: treat the board as friendly, not as proof.

- Passwords go to Firebase over HTTPS and are never saved by the app.
- A sign-in token is kept in `%APPDATA%\RiseUp\session.txt`, not encrypted.
  "Sign out" deletes it.
- Progress is kept per account on this PC only. It does not sync between PCs.
- The blocked-site list is shared by every account, and signing out does not
  turn the blocker off.
