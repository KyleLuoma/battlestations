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
```

The service defaults to port 8095 on the LAN. Open
`http://<raspberry-pi-address>:8095` and enter the token from `editor-token`.
Use a trusted network only; terminate HTTPS through a reverse proxy before
exposing the editor beyond it.

Operational commands:

```bash
systemctl status battlestations-editor
journalctl -u battlestations-editor -f
sudo systemctl restart battlestations-editor
```
