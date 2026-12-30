# Tasks

Three pull requests, in order. Nothing starts until the plan is reviewed.

## 1. PR A: repositories and catalog (core)

- [x] 1.1 Record a small invented catalog as a test fixture (packages come with PR B)
- [x] 1.2 Add `ureq` and `tar`; allow the new licences in `deny.toml`; check the licence notices
- [x] 1.3 `Fetch` trait, HTTPS client (HTTPS only, time and size limits) and a stand-in for tests
- [x] 1.4 `repositories.json`: defaults, add, turn off, remove, address checks, damaged file
- [x] 1.5 Catalog fetch, cache and parse with its limits; the "cannot be used yet" rule; version comparison
- [x] 1.6 ADR: network only on request, HTTPS only

## 2. PR B: download and update (core)

- [x] 2.1 Download to `.part` with progress, cancel and the size limit
- [x] 2.2 Install through the import checks, with the one-module rule
- [x] 2.3 Replace with the journal; recovery when the library opens; tests that stop after each file
- [x] 2.4 Record where a module came from; offer updates
- [x] 2.5 Test that removal and update leave the search index right

## 3. PR C: shell and screen

- [x] 3.1 Commands, `download-progress` event, types, `fakeRepositories.ts`
- [x] 3.2 Library: available list with filters, download and cancel, update button, repositories card, first-use notice, add-repository form
- [x] 3.3 Component tests; keyboard and 360 px checks
- [x] 3.4 Compare with the mockup and list the differences for the owner
- [x] 3.5 Help text, `screens.mdx` and the milestones page
- [x] 3.6 Real download from each default repository on a desktop build (Linux debug build, 2026-12-30; cancel and update not tried against the servers)
