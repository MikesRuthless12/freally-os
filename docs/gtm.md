
⟦RECOVERY: 8192 bytes of this file could not be recovered here⟧
recording the real OS. *Return:* the archive is the proof. Expect it to compound over months, not weeks.
2. **The Freally community** (Discord, existing app users). Post every closeout. *Effort:* low. *Return:* the first 25–50 testers, and people who already like the look.
3. **X (build in public).** Three posts a week: the boot number, one screenshot with one sentence, one honest "this broke today." *Effort:* ~1 h/week. *Return:* reach among developers. Slow to build, but cheap.
4. **r/osdev and r/rust.** Milestone posts only (`v0.4.0` desktop, `v0.5.0` real laptop, `v0.6.0` the Brain, `v0.8.0` testers), always technical, never promotional. *Return:* high-quality testers like Sam; credibility with the people most likely to be sceptical.
5. **Hacker News.** One Show HN at the tester launch, one at a later milestone (self-hosting, the Windows layer's first app). *Return:* a spike of sign-ups. A bad day here is remembered, so only post with a strong build.
6. **The docs site.** The ladder, the what-works page, the Network and Verify pages, devlog archive pages and the sign-up. *Return:* where every other channel points.
7. **The public GitHub repo** (AGPL-3.0-only). A README that is the best short tour of the project, issues open for reports, and releases (from `v1.0.0`) with checksums. *Return:* credibility with developers, and a home for hardware reports.

Not used: paid ads, influencers, Product Hunt (there's no product to download), and any analytics or tracking pixels on the site.

## 7. Content Strategy

| Series | Format | Where | How often |
|---|---|---|---|
| **The boot counter** | 30–60 s: power on to desktop with a stopwatch, then the timeline | Shorts, X | weekly |
| **Every process explained** | 5–10 min walk through Monitor, then the code behind one process | YouTube, docs-site devlog | at milestones |
| **How it's built** | deep dives: the seal and Merkle tree, IPC handoff, stroke fonts, the Blender UI pipeline, the Brain changing a live OS, the CDP test leg | YouTube long-form, docs site | monthly |
| **Honest Friday** | one thing that broke this week and how it was fixed | X, Discord | weekly |
| **The 10x scorecard** | the measured numbers against the AI-built OS field, sourced and dated | docs site, a video | at each RC |
| **The ladder** | what's done, what's next | docs site | every closeout |

Every video is recorded from the real OS (the fleet's *every feature filmed in the real app*), with the fleet cursor visible. No mock-ups, no renders passed off as the running system, and no hype words (vision § 4).

## 8. Community Strategy

**Where the audience already is:**
- r/osdev, the OSDev wiki and forum, and the OSDev Discord (Sam);
- r/rust and the Rust users' forum (Rust fans);
- the Freally server on Discord, plus producer communities like r/makinghiphop and r/edmproduction (Jay, only once audio works; posting before then would be promotion with nothing to show);
- r/privacy and r/degoogle (Dana and Sam, from the Network page onward).

**How to show up:** answer questions in OS-dev spaces with what Freally OS learned (UEFI quirks, i8042 on modern laptops, boot timing) and link only when asked. In the Freally server on Discord, run a `#freally-os` channel: every closeout's notes, tester waves, and the three-question form. Build community around the testers, not around Mike: thank them publicly, put their hardware reports on the compatibility list (with consent), and let the nightly circle vote between two candidate names when a register app needs one.

## 9. Key Metrics

There's no telemetry, so every number is either Mike's own measurement, a count on the docs site's server (no cookies, no per-visitor data), or something people chose to send.

| Stage | Metric | Target by `v0.8.0` + 12 weeks |
|---|---|---|
| Acquisition | Tester sign-ups | 300 |
| Acquisition | Devlog followers (all channels) | 1,000 |
| Activation | Testers who reported a boot | 100 |
| Activation | Share reaching the desktop | ≥ 70% |
| Retention | Testers who booted ≥ 2 builds | ≥ 30% |
| Retention | Weeks in a row with a devlog post | 12 of 12 |
| Insight | Hardware reports received | 60 |
| Insight | Three-app answers ranked | ≥ 80 answers |
| Proof | The 10x scorecard axes ahead of the field | boot speed and proof-it-works by `v0.8.0` |
| Revenue | n/a (free forever). Indirect: Freally app interest from OS followers, never tracked per person | — |

## 10. Budget Considerations

- **Free:** YouTube, X, Reddit, Discord, Hacker News, the public GitHub repo, the docs site on the fleet's existing hosting, OBS for screen capture, and `cargo xtask showcase` for recordings from the real OS.
- **Small one-off costs:** USB drives (the release-key pair and test sticks); a second, cheap used laptop for hardware coverage (recommended before `v0.8.0`, so "runs on real hardware" means more than one machine).
- **Static hosting for tester images:** free tiers cover 100 testers × a ~1 GB image.
- **Where to spend first:** a second test machine. Hardware coverage is the axis where AI-built operating systems are weakest and where Freally OS can most clearly pull ahead.
- **Not worth spending on:** ads, paid promotion, a third-party newsletter service (it would hold testers' emails), analytics tools.

## 11. Risks

- **"Another vibe-coded OS."** The press and r/osdev are tired of AI-built operating systems announced and abandoned. *Mitigation:*
  - lead with evidence (real hardware, the test counts, the boot timeline, the weekly cadence) and never with claims;
  - be open that Mike builds it with Claude Code as his coding agent and that nothing AI is inside it. Concealment would be found and punished; openness plus years of releases is the answer;
  - avoid "10x" in public until the scorecard proves an axis.
- **Open source, closed contribution.** People will open pull requests and be told no. *Mitigation:* `CONTRIBUTING.md` explains why in the calm-guardian voice, issues and hardware reports are welcomed and credited, and forks are explicitly fine under another name. Public code, reproducible builds (the Verify page) and the Network page carry the trust.
- **The tester image fails on too many setups.** *Mitigation:* waves of 25, a ≥ 70% gate before Show HN, and copy-paste VM settings tested cold by two people.
- **Overpromising the long tracks.** The Windows layer, the browser and the app suite are years out. *Mitigation:* the public ladder shows only rungs that are planned in detail; long tracks appear as "later," never with dates.
- **Trademarks.** App names and "Freally OS" itself. *Mitigation:* the same screening the Freally plugins get, before any name is public.
- **Mike's time.** A weekly devlog plus an OS plus the other Freally products is a lot. *Mitigation:* Shorts come straight from `showcase` recordings, Honest Friday is one paragraph, and when time is short the devlog shrinks before the build slows.
