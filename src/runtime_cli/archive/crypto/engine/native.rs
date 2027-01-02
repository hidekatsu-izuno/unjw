//! JSSE records for a default client with endpoint verification.
use super::*;

pub(super) struct Client {
    pub(super) engine: unjw_net::records::Engine,
    pub(super) suites: Vec<&'static str>,
    pub(super) rules: Arc<tls::policy::Rules>,
}
impl Client {
    pub(super) fn transfer(
        &mut self,
        state: &mut Engine,
        wrap: bool,
        source: &[u8],
        target: &mut [u8],
    ) -> Transfer {
        let result = if wrap {
            self.wrap(state, source, target)
        } else {
            self.unwrap(state, source, target)
        };
        let Ok(mut result) = result else {
            return Transfer::status(if state.handshaking {
                jca::TLS_HANDSHAKE_FAILURE
            } else {
                jca::TLS_FAILURE
            });
        };
        result.handshake = if self.engine.has_output() || state.closing && !state.outbound_done {
            jca::NEED_WRAP
        } else if state.handshaking && self.engine.ready() && !state.closing {
            let Some(host) = state.peer.clone() else {
                return Transfer::status(jca::TLS_HANDSHAKE_FAILURE);
            };
            if !self
                .engine
                .suite()
                .is_ok_and(|suite| self.suites.contains(&suite))
            {
                return Transfer::status(jca::TLS_HANDSHAKE_FAILURE);
            }
            let Ok(session) =
                tls::Session::from_native_records(&self.engine, host, state.peer_port, &self.rules)
            else {
                return Transfer::status(jca::TLS_HANDSHAKE_FAILURE);
            };
            state.session = session;
            state.handshaking = false;
            jca::FINISHED
        } else if state.handshaking && !state.closing {
            jca::NEED_UNWRAP
        } else {
            jca::NOT_HANDSHAKING
        };
        result
    }

    fn wrap(
        &mut self,
        state: &mut Engine,
        source: &[u8],
        target: &mut [u8],
    ) -> io::Result<Transfer> {
        let mut result = Transfer::status(jca::ENGINE_OK);
        if !self.engine.has_output() {
            if state.closing {
                if self.engine.ready() && !state.outbound_done {
                    self.engine.close()?;
                }
                state.outbound_done = true;
            } else if !state.handshaking && !source.is_empty() {
                let size = source.len().min(APPLICATION);
                if target.len() < size + (PACKET - APPLICATION) {
                    return Ok(Transfer::status(jca::OVERFLOW));
                }
                result.consumed = self.engine.encrypt(&source[..size])?;
            }
        }
        while self.engine.has_output() {
            let len = self.engine.next_record_size()?;
            let Some(buf) = target[result.produced..].get_mut(..len) else {
                if result.produced == 0 {
                    result.status = jca::OVERFLOW;
                }
                break;
            };
            result.produced += self.engine.take_output(buf)?;
        }
        if state.outbound_done && !self.engine.has_output() {
            result.status = jca::CLOSED;
        }
        Ok(result)
    }

    fn unwrap(
        &mut self,
        state: &mut Engine,
        source: &[u8],
        target: &mut [u8],
    ) -> io::Result<Transfer> {
        let mut result = Transfer::status(jca::ENGINE_OK);
        if self.engine.has_output() {
            return Ok(result);
        }
        if !state.pending.is_empty() {
            return Ok(state.deliver(target));
        }
        let Some(len) = record_size(source) else {
            return Ok(Transfer::status(jca::UNDERFLOW));
        };
        if len > PACKET {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let Some(packet) = source.get(..len) else {
            return Ok(Transfer::status(jca::UNDERFLOW));
        };
        self.engine.feed(packet)?;
        result.consumed = len;
        if !state.handshaking {
            let mut plaintext = [0; APPLICATION];
            match self.engine.decrypt(&mut plaintext) {
                Ok(0) => {
                    state.inbound_done = true;
                    state.closing = true;
                    result.status = jca::CLOSED;
                }
                Ok(n) if n <= target.len() => {
                    target[..n].copy_from_slice(&plaintext[..n]);
                    result.produced = n;
                }
                Ok(n) => {
                    state.pending.extend_from_slice(&plaintext[..n]);
                    result.status = jca::OVERFLOW;
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(e),
            }
        }
        Ok(result)
    }
}
