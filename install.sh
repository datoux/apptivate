#!/bin/sh
# Builds aptivate, installs it to ~/bin and starts it now and at login.
# Safe to re-run after an update; an existing config is kept.
set -eu
cd "$(dirname "$0")"

if pgrep -xq Apptivate; then
    echo "Quit Apptivate first (and remove it from your login items):" >&2
    echo "both apps would react to the same shortcuts." >&2
    exit 1
fi

label=local.aptivate
bin="$HOME/bin/aptivate"
config="$HOME/.config/aptivate/config.toml"
plist="$HOME/Library/LaunchAgents/$label.plist"
log="$HOME/Library/Logs/aptivate.log"

cargo build --release --locked
mkdir -p "$(dirname "$bin")"
install -m 755 target/release/aptivate "$bin"

if [ ! -e "$config" ]; then
    mkdir -p "$(dirname "$config")"
    cp config.example.toml "$config"
fi
"$bin" --check || echo "Continuing without the shortcuts listed above." >&2

mkdir -p "$(dirname "$plist")"
cat > "$plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key><string>$label</string>
    <key>ProgramArguments</key><array><string>$bin</string></array>
    <key>RunAtLoad</key><true/>
    <key>KeepAlive</key><dict><key>Crashed</key><true/></dict>
    <key>LimitLoadToSessionType</key><string>Aqua</string>
    <key>ProcessType</key><string>Interactive</string>
    <key>StandardErrorPath</key><string>$log</string>
</dict>
</plist>
EOF

domain="gui/$(id -u)"
if launchctl print "$domain/$label" >/dev/null 2>&1; then
    launchctl bootout "$domain/$label"
    sleep 1
fi
launchctl bootstrap "$domain" "$plist"
echo "Installed. Config: $config  Log: $log"
