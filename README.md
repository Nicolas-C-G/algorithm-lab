Algorithm Lab tunnel on Ubuntu
This covers the full cycle: install the OpenAI tunnel client, configure it for Algorithm Lab, verify it from ChatGPT, then stop and uninstall it. Run the commands on your Ubuntu host. Algorithm Lab runs inside Docker Sandbox and serves MCP at http://127.0.0.1:8080/mcp. The tunnel client connects to that address from the host.

1. Install tunnel-client
Check whether it’s already installed:

command -v tunnel-client

tunnel-client --version

On the PC where tunnel-client profiles list already showed rust-sandbox, you can skip this installation. On a fresh Ubuntu machine, run uname -m. The example below is for x86_64 and uses the v0.0.23 Linux amd64· 

sudo apt update
sudo apt install -y curl unzip ca-certificates

(
  set -euo pipefail
  workdir=$(mktemp -d)
  trap 'rm -rf -- "$workdir"' EXIT
  cd "$workdir"

  archive=tunnel-client-v0.0.23-linux-amd64.zip
  release=https://github.com/openai/tunnel-client/releases/download/v0.0.23

  curl -fLO "$release/$archive"
  curl -fLO "$release/SHA256SUMS.txt"
  awk -v file="$archive" '$2 == file' SHA256SUMS.txt | sha256sum -c -

  unzip -q "$archive" -d extracted
  binary=$(find extracted -type f -name tunnel-client -print -quit)
  test -n "$binary"
  mkdir -p "$HOME/.local/bin"
  install -m 755 "$binary" "$HOME/.local/bin/tunnel-client"
)

export PATH="$HOME/.local/bin:$PATH"
tunnel-client --version

If a new terminal can’t find tunnel-client, run the export PATH line there too.

2. Create the OpenAI tunnel and get its runtime key
  1. In OpenAI Platform → Tunnels, create or reuse a tunnel for Algorithm Lab and associate it with the ChatGPT workspace where you’ll use the plugin.
  2. Copy the full tunnel ID, which starts with tunnel_. The configuration script takes this ID as its argument.
  3. In OpenAI Platform → API keys, create or reuse a runtime API key whose identity has Tunnels Read + Use in the organization that owns the tunnel. You’ll enter this key at a hidden prompt when starting the client. OpenAI Secure MCP Tunnel guide

3. Start Algorithm Lab
For a fresh checkout:

git clone --branch docs/algorithm-lab-sdd \
  https://github.com/Nicolas-C-G/algorithm-lab.git
cd algorithm-lab

If you already have the checkout, open it and switch to docs/algorithm-lab-sdd. On a fresh machine with Docker Sandboxes (sbx) and Python 3 installed, run ./install-lab.sh once. Then start the lab from the repository root:

./start-lab.sh

Keep this terminal open. If the lab is already running, use that session. Restarting the server or sandbox clears lab records, including reports. 

4. Configure and run the tunnel
Open a second Ubuntu terminal in the repository root. If the algorithm-lab profile is missing, run the first line, paste the tunnel ID, then run the remaining lines in that terminal:

read -rp 'Algorithm Lab tunnel ID: ' ALGORITHM_LAB_TUNNEL_ID
./configure-tunnel.sh "$ALGORITHM_LAB_TUNNEL_ID"
tunnel-client profiles list

The profile list should show algorithm-lab. The script sets the MCP endpoint to 127.0.0.1:8080/mcp and the tunnel client’s health listener to 127.0.0.1:8081. Configuration script

Now run the first line below and paste the runtime API key at the hidden prompt. Then run the remaining lines:

read -rsp 'Tunnel runtime API key: ' CONTROL_PLANE_API_KEY
printf '\n'
export CONTROL_PLANE_API_KEY

tunnel-client doctor --profile algorithm-lab --explain &&
tunnel-client run --profile algorithm-lab

Leave the terminal open and check the startup logs for the connection. This foreground setup can show an empty tunnel-client runtimes list because that command lists managed runtimes.

5. Verify from ChatGPT
In ChatGPT → Plugins → Add custom MCP server, choose Tunnel and select the Algorithm Lab tunnel. If you already created the plugin, enable it in the chat. Then ask ChatGPT to call get_lab_settings using the Algorithm Lab plugin. A successful response verifies the connection with a read-only call.

If app setup is rate limited, leave both processes running and retry after a pause. If the tunnel is missing from the picker, check the workspace association and Tunnels Read + Use permission. OpenAI Secure MCP Tunnel guide

6. Stop and uninstall
To stop the tunnel temporarily, press Ctrl+C in the tunnel terminal, then clear the credentials from that shell:
unset CONTROL_PLANE_API_KEY ALGORITHM_LAB_TUNNEL_ID

To uninstall the Algorithm Lab tunnel, run tunnel-client profiles list to confirm the profile path, then remove the dedicated profile. The default location is:

profile_dir="${TUNNEL_CLIENT_PROFILE_DIR:-${XDG_CONFIG_HOME:-$HOME/.config}/tunnel-client}"
rm -i -- "$profile_dir/algorithm-lab.yaml"

Remove the Algorithm Lab plugin in ChatGPT and delete its dedicated tunnel in OpenAI Platform. Revoke the API key only if you created it solely for this tunnel. Since your rust-sandbox profile also uses tunnel-client, keep the shared executable if you still use that setup. If you installed the client under ~/.local/bin and have retired all your tunnels, remove it with rm -i -- "$HOME/.local/bin/tunnel-client".

To uninstall Algorithm Lab itself as well, save any reports you need first. From the checkout, stop the lab and remove its sandbox. Removing the sandbox discards its session data.

./stop-lab.sh
sbx stop algorithm-lab
sbx rm algorithm-lab

If you created the optional algorithm-lab-tools:local sandbox template, remove it with sbx template rm algorithm-lab-tools:local. The repository checkout and host logs remain. Algorithm Lab uninstall instructions
