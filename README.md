# Nexus protocol

Native Rust encoding, decoding and packet structs for Minecraft: Bedrock Edition, used by
[Nexus Client](https://github.com/Nexus-Client/nexus-client). Nexus targets protocol **2225**
(Bedrock 1.26.60), exported by `nexus_protocol_v2225`.

| Crate | What it holds |
| --- | --- |
| `nexus_protocol_codec` | Wire encoding and decoding: varints, strings, vectors, the `ProtoCodec` traits |
| `nexus_protocol_macros` | Derive macros that generate packet codecs |
| `nexus_protocol_traits` | Shared traits every protocol version implements |
| `nexus_protocol_v662` … `nexus_protocol_v2225` | Packet and type structs per protocol version; each version reuses unchanged structs from older ones |
| `nexus_nbt` | NBT encoding and decoding (little-endian, network and big-endian) |

There is no transport here: RakNet, NetherNet, login and encryption live elsewhere.

```sh
cargo test --workspace
```

## License

Apache-2.0 (`LICENSE`). Derived from [bedrock-rs](https://github.com/bedrock-crustaceans/bedrock-rs)
and [nbtx](https://github.com/bedrock-crustaceans/nbtx) by the bedrock-crustaceans contributors;
`UPSTREAM.md` pins the source commits. Not affiliated with Mojang or Microsoft.
