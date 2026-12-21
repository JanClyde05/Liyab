# Submitting Liyab IDE 0.1.0 to the Microsoft Store: what to click, in order

Liyab IDE | Created by Jan Clyde T. Talosig | written on 21 December 2026

This is the owner's list. The texts to paste are in [STORE-LISTING.md](STORE-LISTING.md), and where
each gate stands is in [RELEASE-0.1.0.md](RELEASE-0.1.0.md). The steps follow Microsoft's own pages
as they were read on 21 December 2026; their addresses are at the end. Partner Center changes its
screens now and then, so a button may have another name than here: the fields are the same.

## What only you can do, and what is already done

| Step | Who | About how long |
|---|---|---|
| 1. Open the developer account | you (an identity document and a selfie) | 15 minutes, then Microsoft's check |
| 2. Reserve the name "Liyab IDE" | you | 2 minutes |
| 3. Copy three values into the chat | you | 1 minute |
| 4. Make the Store package with those values, and test it on a clean Windows | the developer | about 50 minutes, with 4 GB of memory free |
| 5. Say "push", so that the privacy policy has its address | you, then the developer | 1 minute |
| 6. Fill in the submission and upload the package | you, pasting from STORE-LISTING.md | 20 minutes |
| 7. Submit for certification | you | Microsoft: up to three business days |

## 1. Open the developer account

1. Go to https://storedeveloper.microsoft.com and press **Get started for free**. Microsoft says this is the
   only way into the new sign-up, which has no fee. Starting from Partner Center itself shows the older one.
2. Choose **Individual developer**. Liyab is a personal, noncommercial project, which is what that kind of
   account is for. It cannot be changed into a company account later.
3. Sign in with your personal Microsoft account, the one that will own the app.
4. The identity check: a government-issued document and a selfie, taken with the phone in good light, with
   the original document.
5. Check the profile it fills in. The publisher name that customers see should be **Jan Clyde T. Talosig**.
6. Press **Go to Partner Center dashboard** and choose the same account. If the tile **Apps and games** is
   not there yet, wait five minutes and refresh.

## 2. Reserve the name

1. In Partner Center open **Apps and games**, then **New product**, then **MSIX or PWA app**.
2. Type `Liyab IDE`, press **Check availability**, then **Reserve product name**.

A reserved name is kept for three months. If the name is taken, stop and say so in the chat: the
name in the package has to be a reserved name, letter for letter.

## 3. Copy three values into the chat

On the page of the app, under **Product management**, open **Product identity**. Copy these three
lines into the chat exactly as they stand. Capitals, spaces and punctuation count.

```text
Package/Identity/Name
Package/Identity/Publisher
Package/Properties/PublisherDisplayName
```

## 4. The Store package (the developer)

With the three values the developer makes the package from the program the full verification worked.
`-Run` names that verification: the script takes the very file its window stage worked, and refuses
when the run did not pass or the file is not the one the run wrote down.

```text
powershell -NoProfile -ExecutionPolicy Bypass -File packaging\make-msix.ps1 `
    -Run 20261221-230006 `
    -IdentityName "<Package/Identity/Name>" -Publisher "<Package/Identity/Publisher>" `
    -PublisherDisplayName "<Package/Properties/PublisherDisplayName>" -Out scratch\msix\store
```

It is not signed: the Store signs what it publishes. Its version is 1.1.0.0, because the Store takes
no package whose first number is 0. Liyab itself still says 0.1.0. The developer checks that its
manifest says what Partner Center says, and makes a second copy signed for testing (the same command
with `-TestSign` and without `-Out`). On that copy, in Windows Sandbox, the developer runs the
certification kit (`packaging\sandbox-wack.ps1`, about ten minutes) and the clean-PC test
(`packaging\sandbox-test.ps1`: a first start from the Start menu, Get ready and Verify for two
boards, then once more with no network, about thirty minutes), as on 21 December with the test
package, and only then names the file to upload. The sandbox needs about 4 GB of memory free: no
other heavy work on the computer meanwhile.

## 5. The privacy policy needs its address

A packaged desktop program must give a privacy policy, also when it collects nothing. Liyab's is
`docs/PRIVACY.md`, and its address will be
https://github.com/JanClyde05/Liyab/blob/main/docs/PRIVACY.md once the branch `main` on GitHub holds
it. That takes a push, and nothing is pushed without your word. Say "push" in the chat and the
developer brings `main` up to the release, puts the tag `v0.1.0` on it and pushes both. Then open
the address once to see that the page is there.

## 6. Fill in the submission

On the page of the app press **Start submission**. A draft opens with six parts. Each can be saved
by itself, in any order.

### Pricing and availability

| Field | What to choose |
|---|---|
| Markets | all (as it stands) |
| Audience | Public audience |
| Discoverability | Make this product available and discoverable in the Microsoft Store |
| Schedule | as soon as possible; never stop |
| Base price | Free |
| Free trial, sale pricing, organizational licensing | none |

### Properties

| Field | What to enter |
|---|---|
| Category | Developer tools |
| Subcategory | Development kits |
| Secondary category | Education |
| Does this product access, collect or transmit personal information? | No |
| Privacy policy URL | from STORE-LISTING.md (give it all the same: a desktop program must) |
| Website | from STORE-LISTING.md |
| Support contact info | from STORE-LISTING.md |
| Product declarations | as STORE-LISTING.md says: accessibility and generative AI stay unticked |
| System requirements | keyboard and mouse required; memory 4 GB at least, 8 GB recommended |

### Age ratings

Answer the questionnaire as STORE-LISTING.md says: a tool, and no to every question. Press **Save
and generate**. Microsoft passes the publisher name and the e-mail address of the account to IARC,
which sends the rating certificate by e-mail when the app is published.

### Packages

Upload the file the developer names in the chat, `scratch\msix\store\Liyab_1.1.0.0_x64.msix`, and
wait until it says **Validated**. If Partner Center complains about the name, the publisher or the
version, copy its words into the chat: those three are what this check is about.

### Store listings

Add the listing for **English (United States)** and paste from STORE-LISTING.md: the description,
the features (one a line), what is new, the search terms, the copyright line, the additional licence
terms and "Developed by". Upload the screenshots in the order they are numbered, each with its
caption. The 1:1 app tile icon of 300 x 300 is with them.

### Submission options

| Field | What to enter |
|---|---|
| Publishing hold options | publish as soon as it passes certification |
| Notes for certification | from STORE-LISTING.md, with the date of the day |
| Restricted capabilities, runFullTrust | from STORE-LISTING.md |

## 7. Before you press Submit for certification

Five things only a person can see. None takes long, and the first two are the ones a tester at
Microsoft will meet first.

1. Start Liyab once and watch the intro and the full-screen start.
2. Listen to Lia read two steps of a lesson through the speakers.
3. Use the menus and the editor with the keyboard and the mouse for a minute.
4. Upload a blink to the RP2040-Zero and to the ESP32-C3 SuperMini (never the thesis ESP32-S3).
5. Read the description once as a stranger would.

Then press **Submit for certification**. Microsoft tests for security, for technical compliance and
for content, and says this can take up to three business days. If it fails, the report names a
policy number: copy the report into the chat.

## What stands behind the package

As of 22 December 2026, after the deep check the owner asked for on 21 December. [TESTS.md](TESTS.md) has the
record, and [RELEASE-0.1.0.md](RELEASE-0.1.0.md) says where each gate stands.

| What | Result |
|---|---|
| The source | Commit `68118cd`: Round 19 (`80eae9a`), the release commits of 21 December, and the two commits of the deep check, `3c301bd` and `68118cd`, which mend 26 faults with their tests. The commits after it change only `docs/`, `packaging/` and `README.md`. Source mark `cd54f63a...`. |
| Full verification `20261221-230006` | Passed every stage, 21 December 23:00 to 22 December 02:47: 428 workspace, 29 kit and 65 verifier tests; 401 lessons; 3,101 clips; Lia's contracts and guards; 124 runs of the window at four sizes, 1,816 assertions; 2,904 firmware builds for ten boards. |
| The program in the package | `liyab.exe`, SHA-256 `22acc64a9640c3b41d872050e443c9d0403818dae7336de736a5ae6a228bdd00`: the very file the window stage of that run worked. `make-msix.ps1 -Run` refuses any other. |
| Lia | The checker of that run gives the 2,528 questions of Round 19 the replies that were graded, byte for byte. |
| A clean checkout | The 997 tracked files of `68118cd` build, without her voice and encoder, which are not in Git. |
| The package | Version 1.1.0.0 (the Store takes no first number 0). Test-signed copy of 22 December, 02:50: 275.6 MB, SHA-256 `c531454b...`. The one to upload is made in step 4, with the Store's names. |
| Windows App Certification Kit | **Not yet run on the package of 22 December**: Windows Sandbox refused its logon command at 02:57 while the owner's own jobs held every processor. On the package of 21 December, made from the program before the deep check: **PASS**, 24 tests, on a clean Windows 10 in Windows Sandbox (12:16 to 12:25), and before that on the night's first test package (05:01 to 05:14). Only the optional "Blocked executables" does not pass: S mode, which the description names. Run again in step 4 on the package with the Store's names. |
| On a clean Windows, from the package | Not yet run on the package of 22 December. On the package of 21 December, 12:31 to 12:53, Windows Sandbox: installed in 11 s; started from the Start menu with no options, the intro plays, the window fills the screen, the program answers Windows throughout and closes when asked; Get ready and Verify for the RP2040-Zero ("It builds, in 17 s") and the ESP32-C3 SuperMini ("It builds, in 14 s"). First done on 19 December with the package of that day. |
| With no network | Not yet run on the package of 22 December. On the package of 21 December, at 12:57, Windows Sandbox with no network: the same first start; Get ready says "Could not fetch ... Is the computer online?" and offers "Get ready again"; Verify says what is missing; the program ends when asked. The same on this computer with every request sent to a closed port, where Lia also still answered. |
| The pictures | Nine, 1366 x 768, the program's own, taken again on 22 December by the program of that run. Each was looked at. |
| Not run | The certification kit, the clean-PC test and the test with no network on the package of 22 December (they wait for a quiet computer). The five checks of step 7. The ESP32, S2 and S3 on a clean PC. A computer in S mode. A screen reader. A second grader for Lia's answers. |

## Microsoft's pages these steps come from

- Opening an account: https://learn.microsoft.com/windows/apps/publish/partner-center/open-a-developer-account
- Getting started and reserving a name: https://learn.microsoft.com/windows/apps/publish/get-started
- The readiness checklist for MSIX: https://learn.microsoft.com/windows/apps/publish/store-readiness-checklist
- The parts of a submission: https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/create-app-submission
- Package requirements and version numbers: https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/app-package-requirements
- Screenshots and images: https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/screenshots-and-images
- Submission options and restricted capabilities: https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/manage-submission-options
- Product declarations: https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/product-declarations
- When a submission fails: https://learn.microsoft.com/windows/apps/publish/fix-submission-failures
- The Store Policies, version 7.20: https://learn.microsoft.com/windows/apps/publish/store-policies
- The App Certification Kit: https://learn.microsoft.com/windows/uwp/debug-test-perf/windows-app-certification-kit
