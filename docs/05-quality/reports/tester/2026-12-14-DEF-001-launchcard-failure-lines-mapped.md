Role: tester

# DEF-001 (minor): failure and non-game lines get a specific, misleading status
Found in: UI-LAUNCHCARD-TEXT r1. Spec section 4 says error lines show the generic string, but the substring table gives a specific one.
Steps: `stepText('Could not set up D3DMetal: boom')`.
Expected: "Getting things ready" (spec: error lines fall to row 7). Actual: "Getting the graphics parts".
Same family: "<verb> was not installed, going on without it: e", "winetricks could not be fetched, going on without it", "What is left running is the installer's servers: ending them" ("Starting the game").
Impact: the card briefly states a step as in progress when it failed or ended. Short-lived, no leak of tool output. Severity minor; Designer/PM to decide: add a "could not" / "was not installed" / "left running" guard before the table, or accept.
