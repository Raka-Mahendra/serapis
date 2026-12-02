# Security policy

## Supported versions

There are no releases yet. The project is at the design stage, so there is no attack surface to
exploit. This policy takes effect when M1 produces the first build.

| Version | Supported |
|---|---|
| (no releases yet) | n/a |

## Reporting a vulnerability

**Do not** open a public issue for a security problem.

Use [GitHub Security Advisory](https://github.com/Raka-Mahendra/Serapis/security/advisories/new),
a private report visible only to maintainers. If that is not possible, contact the maintainer
directly on GitHub ([@Raka-Mahendra](https://github.com/Raka-Mahendra)).

Include where you can:

- build version, host OS, and GPU
- the smallest reproduction steps
- the impact you expect (guest to host escalation? DoS? data leak?)
- logs or diagnostic files, **but do not include personal data or the contents of user files**

We will confirm receipt within 7 days and give an estimate for the fix schedule. Disclosure is
coordinated before publication.

## Threat model

The project's trust boundary:

```
untrusted APK → guest kernel → virtio (fs/snd/input/net) → host supervisor → host user files
```

Areas we watch most closely:

| Area | Risk |
|---|---|
| **virtio-fs** | path traversal, symlink escape; the guest writes outside the shared folder |
| **RPC over `hvc3`** | corrupt frames, giant frames, request floods |
| **Guest → host intents** | an APK triggers `ACTION_VIEW` to execute something on the host |
| **Guest memory limit** | a guest OOM squeezes the host until it stops responding |
| **Update integrity** | an image or kernel is not signed |

As designed, every surface above has a test and a failure mechanism defined in
[design document §5](docs/design/2026-12-01-serapis-design.md).

## Out of scope

The following are **not** vulnerabilities and will not be handled as security reports:

- An app that refuses to run because of Play Integrity or root/VM detection. This is a
  limitation already documented in [README](README.md#batasan-yang-diterima).
- A VPN app that does not work. User-mode NAT does not support TUN.
- Apps that detect they are running in a VM.
- Attempts to break DRM (Widevine L1 is not available).
- Attacks that need physical access or administrator rights on the host.

## Principles we hold

1. The guest is never trusted, including the Android system inside it.
2. Files shared with the guest are limited to folders the user picks.
3. Images and kernels are updated with signatures; unsigned updates are rejected.
4. There is no telemetry, so no user data leaves without permission.
