# 30. The browser version is on GitHub Pages

Status: Accepted
Date: 2026-12-30

## Context

`crates/web` runs the machines in a page, but nobody could reach it. The demo video in the README is an
attachment on GitHub, and its link answers 404 to anyone who isn't signed in.

## Decision

Every push to `main` builds the page and publishes it with GitHub Pages. The demo video is published
next to it. It is kept in the branch `media`, not in `main`.

The page brings JetBrains Mono along instead of loading it from Google, so opening it contacts no third
party.

## Alternatives considered

- **Commit the video to `main`**: one branch less, but each new recording adds about 5 MB to it.
- **Fonts from Google**: smaller repo, but it sends the address of every visitor to Google.

## Consequences

- The page always shows `main`, which can be ahead of the last release.
- A new recording needs a push to `media` and a run of the workflow `page`.
