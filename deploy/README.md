# Raspberry Pi Editor Service

Build and transfer Battlestations with `./deploy.sh` as usual. To enable the
editor:

```bash
mkdir -p /home/mind/.config/battlestations
openssl rand -hex 32 > /home/mind/.config/battlestations/editor-token
chmod 600 /home/mind/.config/battlestations/editor-token
sudo install -m 0644 deploy/battlestations-editor.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now battlestations-editor
systemctl cat battlestations-editor | grep ExecStart
```

The service defaults to port 8095 on the LAN. Open
`http://<raspberry-pi-address>:8095` and enter the token from `editor-token`.
Use a trusted network only; terminate HTTPS through a reverse proxy before
exposing the editor beyond it.

The systemd unit expects the OpenAI-compatible model configuration at
`/home/mind/.local/reflection.json`. Without `--ai-config`, the editor still
runs but the AI assistant reports that it is not configured. Keep this model
file outside the public config tree and document download catalog.

When the TUI is running, both processes use
`/home/mind/.config/battlestations/runtime.sock` for same-user control. A
successful editor save is applied live and the browser reports the result. If
the socket is unavailable, the save still succeeds and the browser reports
that the TUI must be restarted.

Backups are listed and restored from the editor's **Backups** dialog. Restore
uses the same validation, revision, and TUI reload path as a normal save.

An existing TUI process launched with an old `examples/set.yaml` command will
not be reloaded from the editor. The TUI now defaults to the canonical set, so
restart it once without an argument (or explicitly with
`config/sets/set.yaml`) before using live reload:

```bash
cd /home/mind
./target/release/battlestations config/sets/set.yaml
```

The control protocol includes the expected active set path and rejects a
reload rather than updating the wrong tree.

## Updating an Existing Unit

From the development machine, run `./deploy.sh` first so that
`/home/mind/deploy/battlestations-editor.service` contains the latest unit.
Then on the Pi:

```bash
cd /home/mind
grep -n 8095 deploy/battlestations-editor.service
sudo install -m 0644 deploy/battlestations-editor.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl reset-failed battlestations-editor
sudo systemctl restart battlestations-editor
systemctl show battlestations-editor -p ExecStart
systemctl status battlestations-editor
```

`systemctl show` must display `--bind 0.0.0.0:8095`. If it still displays 8080,
the Pi source copy is stale; do not continue restarting it. Redeploy the
source with `./deploy.sh`, then repeat the install commands above.

If the updated unit still fails, inspect the actual startup error:

```bash
journalctl -u battlestations-editor -n 30 --no-pager
```

Operational commands:

```bash
systemctl status battlestations-editor
journalctl -u battlestations-editor -f
sudo systemctl restart battlestations-editor
```
