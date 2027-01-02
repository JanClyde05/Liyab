# Submitting Liyab IDE 0.1.0 to the Microsoft Store

Liyab IDE | Created by Jan Clyde T. Talosig | 1 January 2027

The way through Partner Center is a page to open in a browser: every step, every text beside a button that copies it, and the pictures in their order. It is made with

```text
python packaging\store_page.py --online --program <the program of the package>
```

and stands in `scratch\store-upload\upload-guide.html`, with the package and the pictures beside it. Before it is written, each text is counted against the limits of Partner Center, each picture is
measured, the package is opened and its name, publisher and version are read, and the privacy policy is fetched from its address. Where something does not fit, no page is made. Its texts come from
[STORE-LISTING.md](STORE-LISTING.md): a word is changed there, and the page is made again.

Where each gate of the release stands is in [RELEASE-0.1.0.md](RELEASE-0.1.0.md), and what was run in [TESTS.md](TESTS.md).

## Who does what

| Step | Who | About how long |
|---|---|---|
| The developer account | open since Kislap | |
| The package, tested on a clean Windows, and the guide page | the developer | some five hours of the laptop |
| Reserve the name "Liyab IDE" | the owner | 2 minutes |
| Compare three lines on the page Product identity with the page | the owner | 1 minute |
| Fill in the six parts and upload the package | the owner | 25 minutes |
| Five checks that only a person can do | the owner | 5 minutes |
| Submit for certification | the owner | Microsoft takes up to three business days |

The name in the package is the one that Partner Center makes of "Liyab IDE" for this account, `JanClydeJC.LiyabIDE`, as it made the one of Kislap. That is expected and not yet seen: if Product
identity says something else, the package is made again with those words, which takes some minutes.

## The package

```text
powershell -NoProfile -ExecutionPolicy Bypass -File packaging\make-msix.ps1 `
    -Run <ID of the full verification> `
    -IdentityName "JanClydeJC.LiyabIDE" -Publisher "CN=F7C8CE3C-64FB-4130-8632-68FAB51710D9" `
    -PublisherDisplayName 'Jan Clyde "JC"' -Out scratch\msix\store
```

`-Run` names a full verification. The script takes the very program that its window stage worked, and refuses when that run did not pass or when the file is another one.

- **It is not signed.** The Store signs what it publishes.
- **Its version is 1.1.0.0,** for the Store takes no package whose first number is 0. Liyab itself says 0.1.0. A version that was sent in once is never taken again: after a rejection that needs another
  package it becomes 1.1.1.0.
- **A second copy** is signed for testing (`-TestSign`, without `-Out`). On it the certification kit runs (`packaging\sandbox-wack.ps1`), and the test on a clean Windows
  (`packaging\sandbox-test.ps1`), with and without a network. Windows Sandbox wants 4 GB of free memory.

## What was learned from Microsoft's pages

Read on 1 January 2027, and built into the page:

- **The name.** A product name holds the name and nothing else. "Liyab IDE: Embedded Rust, made simple" can be taken for a tagline in the name, so the tagline stands in the description.
- **What is new** stays empty at a first submission.
- **The description** is plain text: no HTML, no code, and no web address in place of words. What Liyab needs from outside (the tools of a board, a download at the first use) stands in its first lines, as
  policy 10.2.4 wants.
- **Privacy.** Every packaged desktop program has to give a privacy policy, also one that sends nothing.
- **Declarations.** "Tested to meet accessibility guidelines" and "Incorporates generative AI features" stay unticked. The first was not tested with a screen reader. The second is about programs that make
  text or pictures with a model while they run. Lia picks from what is written, and the description says that her answers can be wrong.
- **Live generative AI, policy 11.16,** asks for a way to report what a model made. Nothing is made by a model here. Under each answer stands "Not this" all the same.
- **Certification** takes up to three business days. Afterwards Liyab is in the Store within some fifteen minutes, and a search finds it later than its address does.

## If it is rejected

The report names a policy with its number. Copy it into the chat whole. Nothing is lost by a rejection: the submission keeps its texts, and a new one starts from them.

## What stands behind the package

The package of this program is not made yet. It is made when the full verification on the release commit has passed, and then its run, its hash and what the certification kit said stand here.

## Microsoft's pages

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
