# Compliance

Externally-imposed obligations on the project: licensing,
attribution, regulation, and other rules we have to follow
regardless of what we'd prefer. Self-imposed product limits live
as *constraints* inside the section they apply to — see
[`../product/README.md#constraints`](../product/README.md#constraints).

## Obligation classes

### Third-party licenses

- **Rule:** dependencies carry their own license terms. The default egui fonts
  compiled into the app (`epaint_default_fonts`) include OFL-1.1 and
  Ubuntu-font-1.0 parts.
- **Source:** the crates' license metadata.
- **How the project complies:** not reviewed. The v0.1.0 release attaches only
  the executable, with no third-party notices.

Group further obligations by source — e.g. *Data protection*, *App store
policy*.

## Other obligations (open)

- Third-party notices for distributed builds: the v0.2.0 and v0.3.0 archives carry them;
  the v0.1.0 executable has none. Some packages ship no license file, so the
  standard Apache-2.0 and Boost texts were appended to the license file.
- The project's own [`LICENSE`](../../LICENSE) reserves all rights.
