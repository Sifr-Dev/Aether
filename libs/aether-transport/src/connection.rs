use alloc::vec::Vec;
use aether_identity::IdentityBundle;
use crate::Result;
use crate::TransportError;
use crate::handshake::Handshake;
use crate::channel::{Direction, EncryptedChannel};
use crate::crypto_stream::CryptoStream;
use crate::packet::{PacketHeader, Frame, decode_frames, encode_frame};

#[derive(Debug, PartialEq)]
pub enum ConnectionState {
    Initial,
    Handshaking,
    Established,
    Closed,
}

pub struct Connection {
    pub id: u64,
    pub state: ConnectionState,
    pub local_identity: IdentityBundle,
    pub remote_identity: Option<aether_identity::Identity>,
    handshake: Handshake,
    crypto_stream: CryptoStream,
    channel: Option<EncryptedChannel>,
    next_packet_number: u64,
    highest_recv_packet: u64,
    handshake_buf: alloc::vec::Vec<u8>,
    is_initiator: bool,
    send_queue: alloc::vec::Vec<alloc::vec::Vec<u8>>,
    recv_queue: alloc::vec::Vec<alloc::vec::Vec<u8>>,
}

impl Connection {
    pub fn new_initiator(id: u64, local_identity: IdentityBundle) -> Self {
        let mut handshake = Handshake::new_initiator(local_identity.clone());
        let mut crypto_stream = CryptoStream::new();
        
        // Initiator writes the first message immediately
        if let Some(msg) = handshake.next_message() {
            crypto_stream.write(&msg);
        }

        Connection {
            id,
            state: ConnectionState::Handshaking,
            local_identity,
            remote_identity: None,
            handshake,
            crypto_stream,
            next_packet_number: 1,
            highest_recv_packet: 0,
            channel: None,
            handshake_buf: alloc::vec::Vec::new(),
            is_initiator: true,
            send_queue: alloc::vec::Vec::new(),
            recv_queue: alloc::vec::Vec::new(),
        }
    }

    pub fn new_responder(id: u64, local_identity: IdentityBundle) -> Self {
        Connection {
            id,
            state: ConnectionState::Initial,
            local_identity: local_identity.clone(),
            remote_identity: None,
            handshake: Handshake::new_responder(local_identity),
            crypto_stream: CryptoStream::new(),
            next_packet_number: 1,
            highest_recv_packet: 0,
            channel: None,
            handshake_buf: alloc::vec::Vec::new(),
            is_initiator: false,
            send_queue: alloc::vec::Vec::new(),
            recv_queue: alloc::vec::Vec::new(),
        }
    }

    pub fn is_initiator(&self) -> bool {
        self.is_initiator
    }

    pub fn send_message(&mut self, msg: &[u8]) -> Result<()> {
        if self.state != ConnectionState::Established {
            return Err(TransportError::InvalidState);
        }
        self.send_queue.push(msg.to_vec());
        Ok(())
    }

    pub fn receive_messages(&mut self) -> alloc::vec::Vec<alloc::vec::Vec<u8>> {
        let mut msgs = alloc::vec::Vec::new();
        core::mem::swap(&mut msgs, &mut self.recv_queue);
        msgs
    }

    pub fn handle_packet(&mut self, payload: &[u8]) -> Result<()> {
        let (header, header_len) = PacketHeader::decode(payload)?;
        if header.packet_number > self.highest_recv_packet {
            self.highest_recv_packet = header.packet_number;
        }
        
        let frames_data = &payload[header_len..];

        match self.state {
            ConnectionState::Initial | ConnectionState::Handshaking => {
                // Parse frames unencrypted
                let frames = decode_frames(frames_data)?;
                self.process_frames(frames)?;
            }
            ConnectionState::Established => {
                // Parse frames encrypted. The complete frame sequence is the
                // AEAD payload; individual frames are never encrypted again.
                let channel = self
                    .channel
                    .as_mut()
                    .ok_or(TransportError::InvalidState)?;
                let mut plaintext = alloc::vec![0u8; frames_data.len()];
                let len = channel.decrypt(frames_data, &mut plaintext)?;
                let frames = decode_frames(&plaintext[..len])?;
                self.process_frames(frames)?;
            }
            ConnectionState::Closed => return Err(TransportError::ConnectionLost),
        }

        Ok(())
    }

    fn process_frames(&mut self, frames: Vec<Frame>) -> Result<()> {
        for frame in frames {
            match frame {
                Frame::Ack { .. } => {
                    // Very basic ACK handling for Phase 1. 
                    // In a real implementation we track offsets tied to packet numbers.
                    // Here we'll just optimistically advance the send buffer if handshake finishes.
                }
                Frame::Crypto { offset, data } => {
                    self.crypto_stream.receive(offset, data);
                    
                    if let Some(msg) = self.crypto_stream.extract_continuous() {
                        self.handshake_buf.extend(msg);
                        
                        let expected_len = 8787;
                        
                        if self.handshake_buf.len() >= expected_len {
                            let msg_to_process = self.handshake_buf.drain(..expected_len).collect::<Vec<u8>>();
                            
                            if self.state == ConnectionState::Initial {
                                self.state = ConnectionState::Handshaking;
                            }
                            
                            // Feed message to handshake
                            let res = self.handshake.receive_message(&msg_to_process);
                            if let Ok(Some(reply)) = res {
                                self.crypto_stream.write(&reply);
                            } else if let Err(e) = res {
                                panic!("Handshake error: {:?}", e);
                            }
                            
                            // Check if handshake is complete
                            if self.handshake.is_complete() {
                                self.state = ConnectionState::Established;
                                self.remote_identity = self.handshake.remote_identity();
                                if let Ok(key) = self.handshake.session_key() {
                                    self.channel = Some(EncryptedChannel::new(
                                        key,
                                        Direction::from_is_initiator(self.is_initiator),
                                    ));
                                }
                            }
                        }
                    }
                }
                Frame::Stream { id: _, offset: _, data } => {
                    // Stream data arrives as plaintext because the whole frame
                    // sequence was decrypted at packet level. Outside the
                    // established state there is no channel, so unencrypted
                    // stream frames are ignored rather than delivered.
                    if self.state == ConnectionState::Established {
                        self.recv_queue.push(data);
                    }
                }
                Frame::Padding(_) => {}
            }
        }
        Ok(())
    }

    pub fn generate_packets(&mut self) -> Result<Vec<Vec<u8>>> {
        let mut packets = Vec::new();
        
        // Always try to send pending handshake/crypto data first
        while let Some((offset, data)) = self.crypto_stream.read_for_send(1200) {
            let mut packet = alloc::vec![0u8; crate::packet::PACKET_HEADER_SIZE];
            let header = PacketHeader {
                connection_id: self.id,
                packet_number: self.next_packet_number,
            };
            header.encode(&mut packet)?;
            self.next_packet_number += 1;
            
            let frame = Frame::Crypto { offset, data: data.clone() };
            encode_frame(&frame, &mut packet);
            packets.push(packet);
            
            // For now, immediately mark as acked (optimistic)
            self.crypto_stream.mark_acked(offset + data.len() as u64);
        }
        
        match self.state {
            ConnectionState::Initial | ConnectionState::Handshaking => {
                // Crypto packets are already generated above.
            }
            ConnectionState::Established => {
                if let Some(channel) = &mut self.channel {
                    let mut msgs = alloc::vec::Vec::new();
                    core::mem::swap(&mut msgs, &mut self.send_queue);

                    for msg in msgs {
                        // Encrypt the complete frame sequence, matching the
                        // established-state receive path. The record is
                        // [nonce][ciphertext][tag] around the encoded frames.
                        let mut frame_buf = alloc::vec::Vec::new();
                        let frame = Frame::Stream {
                            id: 1, // Single stream for RPC
                            offset: 0, // No proper offset tracking yet
                            data: msg,
                        };
                        encode_frame(&frame, &mut frame_buf);

                        let mut record = alloc::vec![0u8; 24 + frame_buf.len() + 16];
                        let len = channel.encrypt(&frame_buf, &mut record)?;
                        record.truncate(len);

                        let mut packet = alloc::vec![0u8; crate::packet::PACKET_HEADER_SIZE];
                        let header = PacketHeader {
                            connection_id: self.id,
                            packet_number: self.next_packet_number,
                        };
                        header.encode(&mut packet)?;
                        self.next_packet_number += 1;

                        packet.extend_from_slice(&record);
                        packets.push(packet);
                    }
                }
            }
            ConnectionState::Closed => {}
        }
        
        Ok(packets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive_handshake(initiator: &mut Connection, responder: &mut Connection) {
        for _ in 0..64 {
            for packet in initiator.generate_packets().unwrap() {
                responder.handle_packet(&packet).unwrap();
            }
            for packet in responder.generate_packets().unwrap() {
                initiator.handle_packet(&packet).unwrap();
            }
            if initiator.state == ConnectionState::Established
                && responder.state == ConnectionState::Established
            {
                return;
            }
        }
        panic!("handshake did not reach Established");
    }

    #[test]
    fn established_state_delivers_messages_in_both_directions() {
        let mut initiator = Connection::new_initiator(7, IdentityBundle::generate());
        let mut responder = Connection::new_responder(7, IdentityBundle::generate());
        drive_handshake(&mut initiator, &mut responder);

        initiator.send_message(b"ping").unwrap();
        for packet in initiator.generate_packets().unwrap() {
            responder.handle_packet(&packet).unwrap();
        }
        assert_eq!(
            responder.receive_messages(),
            alloc::vec![b"ping".to_vec()]
        );

        responder.send_message(b"pong").unwrap();
        for packet in responder.generate_packets().unwrap() {
            initiator.handle_packet(&packet).unwrap();
        }
        assert_eq!(
            initiator.receive_messages(),
            alloc::vec![b"pong".to_vec()]
        );
    }
}
