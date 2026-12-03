# Contributing to Serapis

Thanks for your interest. The project is still at the **design stage**, with no runnable code
yet. That changes which contributions are useful, so read
[Where contributions help most](#where-contributions-help-most) first.

## Code of conduct

All participation (issues, discussions, pull requests, reviews) is subject to the
[Code of Conduct](CODE_OF_CONDUCT.md). Violations are reported under the procedure there.

## Where contributions help most

| Priority | Form | Example |
|---|---|---|
| **High** | technical criticism of the specification | "gfxstream does not support X on Windows, this plan will fail here" |
| **High** | legal correction | "the license assumption in §9.1 is wrong for component Y" |
| **Medium** | field experience | reports from people who have run crosvm/Waydroid |
| **Medium** | documentation fixes | dead links, typos, ambiguous sentences |
| **Low** | new features | wait until M1 has clear boundaries |

Criticism that kills the plan is **worth more** than praise. If you can show that M0 will fail,
that is the best contribution you can make right now.

## Before opening a pull request

1. **Open an issue first** for changes that touch architecture or legal decisions. Do not write
   code for a large change that has not been agreed.
2. Small fixes (links, typos) can go straight to a pull request.
3. One pull request = one logical change. Do not mix a documentation fix with a decision change.

## Pull request flow

1. Fork, branch from `main` with a descriptive name (`fix/license-matrix`, `docs/adr-0003`).
2. Make the change. For documentation, run the checker:

   ```bash
   python -m tools.check_docs
   python -m tools.i18n_audit
   ```

   The first command checks relative links, asset presence, and SVG validity. The second fails
   when a file still contains Indonesian. Both run in CI, so a local failure means a CI failure.

3. Write the commit message following [Conventional Commits](https://www.conventionalcommits.org/):
   `docs:`, `feat:`, `fix:`, `chore:`, `refactor:`.
4. Sign the commit (DCO, see below).
5. Open the pull request and fill in the template.

## Developer Certificate of Origin

The project uses **DCO**, not a CLA. By signing a commit you state that you have the right to
send the contribution and agree it is released under the project license.

```bash
git commit -s -m "docs: fix the license matrix"
```

The `Signed-off-by:` line is added automatically. Pull requests without a sign-off are not
merged.

## Documentation conventions

The repository is still mostly documents, so the conventions are strict:

- **Markdown**, one sentence per logical line. Do not break a sentence to fit a column width.
- **LF line endings**, no tabs. Set by `.gitattributes` and `.editorconfig`.
- **Technical claims need a source.** For file formats or API behavior, link the official
  documentation. Without one, write it as an explicit assumption.
- **New decisions need an ADR** in [`docs/adr/`](docs/adr/), not a quiet edit to the design
  document. The format is in [ADR-0001](docs/adr/0001-record-architecture-decisions.md).
- **Contracts in [`docs/reference/`](docs/reference/) and profiles in [`profiles/`](profiles/)
  are public interfaces.** Changing them needs an ADR, because a change there forces a change
  on both host and guest.
- **Tables beat paragraphs** for comparisons, numbers, and criteria.

## What will not be accepted

| Rejected | Reason |
|---|---|
| Redistribution of GApps, Play Store, or Google images | copyright infringement, see design document §9.1 |
| Bundling proprietary blobs (libhoudini, Widevine) | the license does not allow it |
| Links to pirated APKs or illegal mirror sites | legal risk for the project |
| Requests to bypass Play Integrity / anti-cheat | that is out of scope, not a bug |
| Telemetry or analytics SDKs | conflicts with principle 5 |

## Running the checks locally

Prerequisite: Python 3.12 or newer. No external dependencies.

```bash
cargo xtask ci
```

`cargo xtask ci` runs `fmt`, `clippy`, the tests, `tools.check_docs`, and `tools.i18n_audit`.
The last two can also be run on their own:

```bash
python -m tools.check_docs
python -m tools.i18n_audit
```

## Questions

Open a [Discussion](https://github.com/Raka-Mahendra/Serapis/discussions) for open questions, or
an issue for something actionable.
