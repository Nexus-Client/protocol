use nexus_protocol_traits::ProtoVersion;
use nexus_protocol_macros::packet;
use nexus_protocol_codec::ProtoCodec;
use nexus_protocol_codec::error::ProtoCodecError;
use std::collections::HashMap;
use std::io::{Read, Write};

#[packet(id = 133, direction = "server_to_client")]
#[derive(Clone, Debug)]
pub struct StructureDataResponsePacket<V: ProtoVersion> {
    pub structure_name: String,
    pub structure_nbt: Option<HashMap<String, nexus_nbt::Value>>,
    pub response_type: V::StructureTemplateResponseType,
}

impl<V: ProtoVersion> ProtoCodec for StructureDataResponsePacket<V> {
    fn serialize<W: Write>(&self, stream: &mut W) -> Result<(), ProtoCodecError> {
        self.structure_name.serialize(stream)?;
        match &self.structure_nbt {
            Some(nbt) => {
                bool::serialize(&true, stream)?;
                nexus_nbt::to_varint_bytes_in(stream, &nbt)?;
            }
            None => bool::serialize(&false, stream)?,
        }
        self.response_type.serialize(stream)?;

        Ok(())
    }

    fn deserialize<R: Read>(stream: &mut R) -> Result<Self, ProtoCodecError> {
        let structure_name = String::deserialize(stream)?;
        let structure_nbt = if bool::deserialize(stream)? {
            Some(nexus_nbt::from_varint_bytes::<HashMap<String, nexus_nbt::Value>>(
                stream,
            )?)
        } else {
            None
        };
        let response_type = V::StructureTemplateResponseType::deserialize(stream)?;

        Ok(Self {
            structure_name,
            structure_nbt,
            response_type,
        })
    }

    fn size_hint(&self) -> usize {
        self.structure_name.size_hint()
            + match self.structure_nbt {
                Some(_) => bool::size_hint(&true) + 1,
                None => bool::size_hint(&false),
            }
            + self.response_type.size_hint()
    }
}
