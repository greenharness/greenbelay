+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Warn before a cluster command prints a secret's value

## Question

`secret-read` looks at files a command reads. It does not see a secret that a
cluster command prints. On 2026-12-16 a homelab ticket session listed the
environment of a Vault pod, as a normal diagnostic step. That listing printed
the transit seal token, which the pod gets as an environment variable. The
token had to be rotated (homelab an-t257). Should `secret-read`, or a sibling
rule, also catch these commands, or cut their output down to names only?

- `kubectl exec … -- env`, `printenv`, or `cat /proc/*/environ` in a pod whose
  env comes from a Secret (`secretKeyRef` / `envFrom`). The first scope to try
  is a namespace list the user configures.
- `kubectl get secret <name> -o yaml|json|jsonpath` without a filter that
  keeps only key names.
- `vault token lookup` without `-accessor`, and `vault token lookup-self`
  without `-field=<f>`. Their `data.id` is the token itself.

## Look at

- `crates/greenbelay-guard/src/rules/secret_read.rs`: its stance is Advise
  only, and the program name decides whether a command is examined.
- `docs/plans/2026-11-20-secret-read-advise.md`.
- The safe form the homelab session used: read the env names and their
  sources from the StatefulSet spec, and `vault read -field=<f>
  auth/token/lookup-self`.

## Answer looks like

- Each of the commands above draws one advice that names the safe form, and
  the safe forms draw none. Corpus cases cover both.
- Or a Resolution that says why a guard cannot judge this reliably, and what
  stands in for it.
