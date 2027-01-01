# MultiBatch-V2
A Windows command-line multi-tool for network and OSINT tasks, built in Rust.
<img width="870" height="522" alt="image" src="https://github.com/user-attachments/assets/d834e199-036f-40cc-9ae7-e7a1f5839a0f" />
## Features

- Show My IP
- DNS Lookup
- Ping Host
- Traceroute
- Port Scanner
- HTTP Headers
- IP Scanner
- Discord Username Info
- Mass Report (Discord)
- Discord Token Info
- Discord Guild Purge
- Bruteforce (Probe)
- HTTP Load / DoS Test
- Phone Lookup
- STUN IP Puller

## Build

```powershell
cargo build --release
```

The executable is at `target\release\MultiBatch-V2.exe`.

### STUN capture build (option 15)

Place the Npcap SDK libraries in:

```
vendor\npcap\x64\wpcap.lib
vendor\npcap\x64\Packet.lib
```

The build script picks them up automatically.
