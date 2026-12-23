# Legal draft

Draft text for the public legal pages (not decided; none are published).
Not legal advice; every `TO CONFIRM` is open until verified.

## Facts to verify before publishing

- The app stores only the user's list of usual suspects (file paths, on the
  device) and has no network code of its own — TO CONFIRM
- Third parties receiving data: none in the app code — TO CONFIRM
- Deletion and export path: the list is a text file the user can copy or
  delete — TO CONFIRM
- Contact address: not decided — TO CONFIRM

Source check, 2026-12-23: the `app` and `scanner` code has no network calls and
writes one file, the usual suspects list. Dependencies were not audited, and `egui-winit` includes
clipboard and link-opening support.

## Privacy

Not decided.

## Terms

Not decided.

## Disclaimer

Not decided.

## Support

Not decided.

## Check before publishing

- [ ] Each statement matches the build submitted — TO CONFIRM
- [ ] Store privacy label answers match the privacy page — TO CONFIRM
- [ ] URLs in the store listing resolve — TO CONFIRM
- [ ] Contact address is monitored — TO CONFIRM
