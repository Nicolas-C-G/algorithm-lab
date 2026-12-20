# Algorithm Lab tunnel on Ubuntu

This covers the full cycle: **install the OpenAI tunnel client, configure it for Algorithm Lab, verify it from ChatGPT, then stop and uninstall it**. Run the commands on your **Ubuntu host**. Algorithm Lab runs inside Docker Sandbox and serves MCP at `http://127.0.0.1:8080/mcp`. The tunnel client connects to that address from the host.

## 1. Install `tunnel-client`

Check whether it’s already installed:

```bash
command -v tunnel-client
tunnel-client --version
```

On the PC where `tunnel-client profiles list` already showed `rust-sandbox`, you can skip this installation. On a fresh Ubuntu machine, run `uname -m`. The example below is for `x86_64` and uses **v0.0.23 Linux amd64**.

```bash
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
```

If a new terminal can’t find `tunnel-client`, run the `export PATH` line there too.

## 2. Create the OpenAI tunnel and get its runtime key

1. In [OpenAI Platform → Tunnels](https://platform.openai.com/settings/organization/tunnels), create or reuse a tunnel for Algorithm Lab and associate it with the ChatGPT workspace where you’ll use the plugin.
2. Copy the full **tunnel ID**, which starts with `tunnel_`. The configuration script takes this ID as its argument.
3. In [OpenAI Platform → API keys](https://platform.openai.com/settings/organization/api-keys), create or reuse a **runtime API key** whose identity has **Tunnels Read + Use** in the organization that owns the tunnel. You’ll enter this key at a hidden prompt when starting the client. [OpenAI Secure MCP Tunnel guide](https://developers.openai.com/api/docs/guides/secure-mcp-tunnels)

## 3. Start Algorithm Lab

For a fresh checkout:

```bash
git clone https://github.com/Nicolas-C-G/algorithm-lab.git
cd algorithm-lab
```
On a fresh machine with Docker Sandboxes (`sbx`) and Python 3 installed, run `./install-lab.sh` once. Then start the lab from the repository root:

```bash
./start-lab.sh
```

Keep this terminal open. If the lab is already running, use that session. **Restarting the server or sandbox clears lab records, including reports.**

## 4. Configure and run the tunnel

Open a second Ubuntu terminal in the repository root. If the `algorithm-lab` profile is missing, run the first line, paste the **tunnel ID**, then run the remaining lines in that terminal:

```bash
read -rp 'Algorithm Lab tunnel ID: ' ALGORITHM_LAB_TUNNEL_ID
./configure-tunnel.sh "$ALGORITHM_LAB_TUNNEL_ID"
tunnel-client profiles list
```

The profile list should show `algorithm-lab`. The script sets the MCP endpoint to `127.0.0.1:8080/mcp` and the tunnel client’s health listener to `127.0.0.1:8081`. [Configuration script](https://github.com/Nicolas-C-G/algorithm-lab/configure-tunnel.sh)

Now run the first line below and paste the **runtime API key** at the hidden prompt. Then run the remaining lines:

```bash
read -rsp 'Tunnel runtime API key: ' CONTROL_PLANE_API_KEY
printf '\n'
export CONTROL_PLANE_API_KEY

tunnel-client doctor --profile algorithm-lab --explain &&
tunnel-client run --profile algorithm-lab
```

Leave the terminal open and check the startup logs for the connection. This foreground setup can show an empty `tunnel-client runtimes list` because that command lists managed runtimes.

## 5. Verify from ChatGPT

In **ChatGPT → Plugins → Add custom MCP server**, choose **Tunnel** and select the Algorithm Lab tunnel. If you already created the plugin, enable it in the chat. Then ask ChatGPT to call `get_lab_settings` using the Algorithm Lab plugin. A successful response verifies the connection with a read-only call.

If app setup is rate limited, leave both processes running and retry after a pause. If the tunnel is missing from the picker, check the workspace association and **Tunnels Read + Use** permission. [OpenAI Secure MCP Tunnel guide](https://developers.openai.com/api/docs/guides/secure-mcp-tunnels)

## 6. Stop and uninstall

### Stop the tunnel temporarily

Press **Ctrl+C** in the tunnel terminal, then clear the credentials from that shell:

```bash
unset CONTROL_PLANE_API_KEY ALGORITHM_LAB_TUNNEL_ID
```

### Uninstall the Algorithm Lab tunnel

Run `tunnel-client profiles list` to confirm the profile path, then remove the dedicated profile. The default location is:

```bash
profile_dir="${TUNNEL_CLIENT_PROFILE_DIR:-${XDG_CONFIG_HOME:-$HOME/.config}/tunnel-client}"
rm -i -- "$profile_dir/algorithm-lab.yaml"
```

Remove the Algorithm Lab plugin in ChatGPT and delete its dedicated tunnel in [OpenAI Platform](https://platform.openai.com/settings/organization/tunnels). Revoke the API key only if you created it solely for this tunnel. Since your `rust-sandbox` profile also uses `tunnel-client`, keep the shared executable if you still use that setup. If you installed the client under `~/.local/bin` and have retired all your tunnels, remove it with:

```bash
rm -i -- "$HOME/.local/bin/tunnel-client"
```

### Uninstall Algorithm Lab itself

Save any reports you need first. From the checkout, stop the lab and remove its sandbox. **Removing the sandbox discards its session data.**

```bash
./stop-lab.sh
sbx stop algorithm-lab
sbx rm algorithm-lab
```

If you created the optional `algorithm-lab-tools:local` sandbox template, remove it with:

```bash
sbx template rm algorithm-lab-tools:local
```

The repository checkout and host logs remain. [Algorithm Lab uninstall instructions](https://github.com/Nicolas-C-G/algorithm-lab/blob/docs/algorithm-lab-sdd/README.md#stop-and-uninstall)
