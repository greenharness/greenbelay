+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greenbelay"]
+++
# Guard the Vault transit token leak path

## Question

From homelab an-t257 (PR 2106): on 2026-12-16 session 30b0ab68 printed the Vault
transit token; it was rotated. What greenbelay rule guards that leak path: should
it refuse the commands, or rewrite them to names only?

## Look at

- The commands to cover: `kubectl exec` in namespace `vault` running `env`,
  `printenv` or `cat /proc/*/environ`; `kubectl get secret vault-transit-token -o yaml|json`;
  `vault token lookup` without `-accessor` (`data.id` is the token).
- The safe recipe to point to: the StatefulSet's env names and sources, and
  `vault read -field=<f> auth/token/lookup-self`.
- homelab `docs/programmes/agents-many-nodes/an-t257-vault-transit-token-printed.md`
  on `origin/main`: the Resolution says the guard is filed, not built.
- `crates/greenbelay-guard/src/rules/`.

## Answer looks like

- A rule that refuses or rewrites each command above and names the safe recipe,
  with a test per command; or a written reason not to guard one of them.

## Done when

The rule is merged with its tests, or the decision not to build it is in this
ticket's Resolution.
