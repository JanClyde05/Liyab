@echo off
rem Sends what is committed to the repository the owner named. It never asks for a
rem password in a window: if this computer is not signed in to GitHub, it says so and ends.
set GIT_TERMINAL_PROMPT=0
set GCM_INTERACTIVE=Never
git -c credential.interactive=never push -u origin main