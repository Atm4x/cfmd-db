#[cfg(target_os="linux")]
mod strict_custody1022 {
    use super::DurableRuntime;
    use crate::RuntimeRecoveryError;
    use kernel_durability as kd;
    use kernel_revision::RowlessRevisionCandidate;
    use std::io::{Read,Write};
    use std::os::unix::{fs::MetadataExt,net::UnixListener};
    use std::path::{Path,PathBuf};
    use std::time::Duration;

    fn denied(reason:&'static str)->RuntimeRecoveryError {
        kd::DurabilityError::Protocol{offset:0,reason}.into()
    }
    fn io_error(error:std::io::Error)->RuntimeRecoveryError {kd::DurabilityError::from(error).into()}

    // This is an OS deployment boundary, not an identity chosen by the RPC.
    fn dedicated_uid()->Result<u32,RuntimeRecoveryError>{
        let status=std::fs::read_to_string("/proc/self/status").map_err(io_error)?;
        let field=|name:&str|status.lines().find_map(|l|l.strip_prefix(name)).ok_or_else(||denied("custody process identity unavailable"));
        let ids=field("Uid:")?.split_whitespace().map(str::parse::<u32>).collect::<Result<Vec<_>,_>>().map_err(|_|denied("custody process UID invalid"))?;
        if ids.len()!=4 || ids[0]==0 || ids.iter().any(|id|*id!=ids[0]) {return Err(denied("custodian must run under dedicated non-root UID"));}
        for name in ["CapEff:","CapPrm:","CapAmb:"] {
            if u64::from_str_radix(field(name)?.trim(),16).map_err(|_|denied("custody capability status invalid"))?!=0 {return Err(denied("custodian must not retain privileged capabilities"));}
        }
        Ok(ids[0])
    }
    fn private_dir(path:&Path,uid:u32)->Result<(u64,u64),RuntimeRecoveryError>{
        let metadata=std::fs::symlink_metadata(path).map_err(io_error)?;
        if !metadata.is_dir()||metadata.file_type().is_symlink()||metadata.uid()!=uid||metadata.mode()&0o077!=0 {
            return Err(denied("custody directory must be a private directory owned by custodian"));
        }
        Ok((metadata.dev(),metadata.ino()))
    }
    fn verify_ancestors(root:&Path,uid:u32)->Result<(),RuntimeRecoveryError>{
        if !root.is_absolute() || std::fs::canonicalize(root).map_err(io_error)?!=root {return Err(denied("custody root must be a canonical absolute path"));}
        for parent in root.ancestors().skip(1) {
            let m=std::fs::symlink_metadata(parent).map_err(io_error)?;
            // A root-owned sticky directory (e.g. /tmp) may contain a private
            // root without allowing unrelated UIDs to replace its entry.
            if !m.is_dir() || m.file_type().is_symlink() || ![0,uid].contains(&m.uid())
                || (m.mode()&0o022!=0 && !(m.uid()==0 && m.mode()&0o1000!=0)) {
                return Err(denied("custody root has an untrusted ancestor"));
            }
        }
        Ok(())
    }

    pub struct StrictCustodyWitness1022 {
        pub external:kd::TcpExternalFreshnessAuthority,
        pub trust:kernel_auth::TrustRootSet,
        pub signer:[u8;32],
    }

    /// Fixed, administrator-provisioned operation. No RPC sets a path, signing
    /// key, source, frame, witness, or arbitrary observation. The application
    /// gets only an admitted/not-admitted response, never a file descriptor.
    pub struct StrictNativeCustodyService1022 {
        root:PathBuf,
        identity:(u64,u64),
        authority_identity:(u64,u64),
        journal_identity:(u64,u64),
        uid:u32,
        activation:kd::ManagedCutoverSpec1024,
        authority:DurableRuntime<RowlessRevisionCandidate>,
        custodian:kd::StrictTargetCustodian1020,
        witnesses:Vec<StrictCustodyWitness1022>,
        generation:kd::TcpWsfrGenerationAuthorityClient999,
        trust:kernel_auth::TrustRootSet,
        policy:kd::ReplicationPeerAuthPolicy,
        frame:kd::SignedReplicationTransportFrame,
        grant:[u8;32],
        ingress:kd::ReplicationTransportIngress,
        serving:Option<DurableRuntime<RowlessRevisionCandidate>>,
    }
    impl StrictNativeCustodyService1022 {
        /// Called inside the dedicated process, after trusted provisioning of
        /// root/authority, root/owner and the fixed target roster. Reattach is
        /// deliberately distinct from first-time activation.
        pub fn open(root:PathBuf,custodian:kd::StrictTargetCustodian1020,
            witnesses:Vec<StrictCustodyWitness1022>,generation:kd::TcpWsfrGenerationAuthorityClient999,
            trust:kernel_auth::TrustRootSet,policy:kd::ReplicationPeerAuthPolicy,
            frame:kd::SignedReplicationTransportFrame,grant:[u8;32],provision:bool,
        )->Result<Self,RuntimeRecoveryError>{
            let uid=dedicated_uid()?;verify_ancestors(&root,uid)?;
            let identity=private_dir(&root,uid)?;
            let authority_identity=private_dir(&root.join("authority"),uid)?;
            let journal_identity=private_dir(&root.join("owner"),uid)?;
            let activation=custodian.require_managed_cutover1024(&root.join("authority"),&root.join("target"),&frame,None,uid,false)?;
            let authority=DurableRuntime::open_rowless_authority(root.join("authority"))?;
            if provision {authority.provision_strict_native_target1021(&custodian)?;}
            else {let store=authority.durability.lock().map_err(|_|kd::DurabilityError::Poisoned)?;custodian.reattach_receiver1022(&store)?;}
            let value=Self{root,identity,authority_identity,journal_identity,uid,activation,authority,custodian,witnesses,generation,trust,policy,frame,grant,ingress:kd::ReplicationTransportIngress::new(),serving:None};
            value.verify_root()?;value.verify_activation(false)?;Ok(value)
        }
        fn verify_root(&self)->Result<(),RuntimeRecoveryError>{
            if dedicated_uid()?!=self.uid {return Err(denied("custody UID changed"));}
            verify_ancestors(&self.root,self.uid)?;
            if private_dir(&self.root,self.uid)?!=self.identity || private_dir(&self.root.join("authority"),self.uid)?!=self.authority_identity || private_dir(&self.root.join("owner"),self.uid)?!=self.journal_identity {
                return Err(denied("custody namespace identity changed"));
            }
            Ok(())
        }
        fn verify_activation(&self,active:bool)->Result<(),RuntimeRecoveryError>{
            let authority=self.authority.durability.lock().map_err(|_|kd::DurabilityError::Poisoned)?;
            let actual=self.custodian.require_managed_cutover1024(&self.root.join("authority"),&self.root.join("target"),&self.frame,Some(&authority),self.uid,active)?;
            if actual!=self.activation{return Err(denied("managed custody activation scope changed"));}
            Ok(())
        }
        fn stage_candidate(&self)->Result<Option<PathBuf>,RuntimeRecoveryError>{
            if self.root.join("target").try_exists().map_err(io_error)? {return Ok(None);}
            let mut candidate=None;
            for entry in std::fs::read_dir(&self.root).map_err(io_error)? {
                let entry=entry.map_err(io_error)?;
                if entry.file_name().to_str().is_some_and(|s|s.strip_prefix("target.cfmd-installing-").is_some_and(|suffix|!suffix.is_empty()&&suffix.bytes().all(|b|b.is_ascii_digit()))) {
                    if candidate.is_some(){return Err(denied("ambiguous custody staging candidates"));}
                    candidate=Some(entry.path());
                }
            }
            Ok(candidate)
        }
        fn receive(&mut self,reader:&mut impl Read)->Result<(),RuntimeRecoveryError>{
            self.verify_root()?;self.verify_activation(false)?;
            if self.serving.is_some(){return Err(denied("target already serving"));}
            let mut witnesses=self.witnesses.iter_mut().map(|w|kd::IndependentSourceWitness979{external:&mut w.external,trust:&w.trust}).collect::<Vec<_>>();
            let target=self.authority.receive_strict_native_checkpoint_wire1021(&self.custodian,self.grant,&self.root.join("owner"),&self.generation,reader,&self.root.join("target"),&self.trust,&self.policy,&self.frame,&mut self.ingress,&mut witnesses)?;
            self.verify_root()?;self.verify_activation(true)?;self.serving=Some(target);Ok(())
        }
        fn recover(&mut self)->Result<(),RuntimeRecoveryError>{
            self.verify_root()?;self.verify_activation(self.serving.is_some())?;
            if self.serving.is_some(){return Ok(());}
            let enrollment={let witnesses=self.witnesses.iter_mut().map(|w|kd::IndependentSourceWitness979{external:&mut w.external,trust:&w.trust}).collect::<Vec<_>>();kd::ReceiverWitnessEnrollment980::new(self.policy.cluster,&witnesses)?};
            let stage=self.stage_candidate()?;
            let witnesses=self.witnesses.iter().map(|w|kd::WsfrWitness982{external:&w.external,trust:&w.trust,pinned_signer:w.signer}).collect::<Vec<_>>();
            let target=self.authority.recover_strict_native_checkpoint1021(&self.custodian,&witnesses,&enrollment,self.grant,&self.root.join("owner"),&self.generation,&self.root.join("target"),&self.trust,&self.policy,&self.frame,stage.as_deref())?;
            self.verify_root()?;self.verify_activation(true)?;self.serving=Some(target);Ok(())
        }
        /// Administrator-only cold serving entry. Not available on the transfer
        /// socket, and never falls back to initial repair or provisioning.
        pub fn resume_committed_serving1023(&mut self) -> Result<(), RuntimeRecoveryError> {
            self.verify_root()?;self.verify_activation(true)?;
            if self.serving.is_some() { return Err(denied("target already serving")); }
            let enrollment = self.enrollment1023()?;
            let witnesses = self.witnesses.iter().map(|w| kd::WsfrWitness982 {
                external: &w.external, trust: &w.trust, pinned_signer: w.signer,
            }).collect::<Vec<_>>();
            let runtime = self.authority.resume_strict_native_serving1023(&self.custodian, &witnesses,
                &enrollment, self.grant, &self.root.join("owner"), &self.generation,
                &self.root.join("target"), &self.trust, &self.policy, &self.frame)?;
            self.verify_root()?;self.verify_activation(true)?;
            self.serving = Some(runtime);
            Ok(())
        }

        fn enrollment1023(&mut self) -> Result<kd::ReceiverWitnessEnrollment980, RuntimeRecoveryError> {
            let witnesses = self.witnesses.iter_mut().map(|w| kd::IndependentSourceWitness979 {
                external: &mut w.external, trust: &w.trust,
            }).collect::<Vec<_>>();
            Ok(kd::ReceiverWitnessEnrollment980::new(self.policy.cluster, &witnesses)?)
        }

        /// Consume the transfer endpoint to hand its sole native runtime to the
        /// trusted application host in the same dedicated UID. The runtime keeps
        /// its exclusive storage lock. No handle is exposed to the IPC client.
        pub fn into_serving_runtime1023(mut self) -> Result<DurableRuntime<RowlessRevisionCandidate>, RuntimeRecoveryError> {
            self.verify_root()?;self.verify_activation(true)?;
            let runtime = self.serving.take().ok_or_else(|| denied("target not admitted for serving"))?;
            if runtime.strict_serving_authority1023.as_ref().is_none_or(|lease|
                !std::sync::Arc::ptr_eq(lease, &self.authority.durability)) {
                return Err(denied("target lost exclusive receiver authority lease"));
            }
            let enrollment = self.enrollment1023()?;
            let witnesses = self.witnesses.iter().map(|w| kd::WsfrWitness982 {
                external: &w.external, trust: &w.trust, pinned_signer: w.signer,
            }).collect::<Vec<_>>();
            let anchor = {
                let authority = self.authority.durability.lock().map_err(|_| kd::DurabilityError::Poisoned)?;
                self.custodian.verify_committed_serving1023(&authority, &witnesses, &enrollment,
                    self.grant, &self.root.join("owner"), &self.generation, &self.root.join("target"),
                    &self.trust, &self.policy, &self.frame)?
            };
            runtime.require_strict_serving_lineage1023(anchor)?;
            self.verify_root()?;self.verify_activation(true)?;
            Ok(runtime)
        }

        /// One request per connection, EOF-delimited. The supervisor owns the
        /// socket ACL; only these three fixed operations are exposed. Status
        /// does not open a target or grant access to any private object.
        pub fn serve_one(&mut self,listener:&UnixListener)->Result<(),RuntimeRecoveryError>{
            let (mut stream,_)=listener.accept().map_err(io_error)?;
            stream.set_read_timeout(Some(Duration::from_secs(10))).map_err(io_error)?;
            stream.set_write_timeout(Some(Duration::from_secs(10))).map_err(io_error)?;
            let result=(||{
                self.verify_root()?;
                let mut op=[0;1];stream.read_exact(&mut op).map_err(io_error)?;
                match op[0] {
                    b'T'=>self.receive(&mut stream),
                    b'R'|b'S'=>{
                        let mut extra=[0;1];if stream.read(&mut extra).map_err(io_error)?!=0{return Err(denied("custody command trailing bytes"));}
                        if op[0]==b'R'{self.recover()}
                        else if let Some(runtime)=&self.serving{self.verify_activation(true)?;runtime.snapshot().map(|_|()).map_err(RuntimeRecoveryError::from)}
                        else {Err(denied("target not admitted for serving"))}
                    },
                    _=>Err(denied("unknown custody operation")),
                }
            })();
            stream.write_all(&[u8::from(result.is_ok())]).map_err(io_error)?;
            Ok(())
        }
    }
    /// A fixed, administrator-configured independent lane. No client chooses
    /// its endpoint, receiver key or resource pin.
    pub struct StrictSourceLane1026 {
        pub client: kd::TcpTransportSequenceClient1014,
        pub receiver: ed25519_dalek::SigningKey,
    }

    /// Owns the original immutable native source, not a copied installation.
    /// The trusted supervisor must first seal/drain the old namespace and
    /// provision the exact root/source and root/owner under a dedicated UID.
    /// All current peers are covered; unknown historical/off-host authorities
    /// are not implied by this contract. No operation authorizes WAL unlink.
    pub struct StrictNativeSourceCustodyService1026 {
        root: PathBuf,
        uid: u32,
        root_identity: (u64,u64),
        source_identity: (u64,u64),
        owner_identity: (u64,u64),
        runtime: DurableRuntime<RowlessRevisionCandidate>,
        custody: kd::SourceCustody1011,
        lanes: std::collections::BTreeMap<kd::ReplicaId, StrictSourceLane1026>,
        witnesses: Vec<StrictCustodyWitness1022>,
        enrollment: kd::ReceiverWitnessEnrollment980,
        generation: kd::TcpWsfrGenerationAuthorityClient999,
        trust: kernel_auth::TrustRootSet,
        policy: kd::ReplicationPeerAuthPolicy,
        signed: kd::SignedReplicationPeerEvidence,
        issue: kd::ReplicationSourceIssue834,
        source: kd::WsfrSource982,
        issuer: ed25519_dalek::SigningKey,
    }

    impl StrictNativeSourceCustodyService1026 {
        pub fn open(root: PathBuf, lanes: Vec<StrictSourceLane1026>,
            mut witnesses: Vec<StrictCustodyWitness1022>, generation: kd::TcpWsfrGenerationAuthorityClient999,
            trust: kernel_auth::TrustRootSet, policy: kd::ReplicationPeerAuthPolicy,
            signed: kd::SignedReplicationPeerEvidence, issuer: ed25519_dalek::SigningKey,
            provision: bool,
        ) -> Result<Self, RuntimeRecoveryError> {
            let uid = dedicated_uid()?;
            verify_ancestors(&root, uid)?;
            let root_identity = private_dir(&root, uid)?;
            let source_path = root.join("source");
            let source_identity = private_dir(&source_path, uid)?;
            let owner_identity = private_dir(&root.join("owner"), uid)?;
            let kd::ReplicationPeerEvidence::SourceIssue(issue) = signed.evidence else {
                return Err(denied("source custody requires signed original issue"));
            };
            let pin = kd::TransportHistoricalSourcePin1025::for_signed_source(&source_path, &policy, &trust, &signed)?;
            let source = kd::WsfrSource982::from_verified_original(&trust, &policy, &signed, issuer.verifying_key().to_bytes())?;
            let enrollment = {
                let views = witnesses.iter_mut().map(|w| kd::IndependentSourceWitness979 {
                    external: &mut w.external, trust: &w.trust,
                }).collect::<Vec<_>>();
                kd::ReceiverWitnessEnrollment980::new(policy.cluster, &views)?
            };
            let mut configured = std::collections::BTreeMap::new();
            for lane in lanes {
                let pins = lane.client.pins;
                let peer = kd::ReplicaId::new(pins.sender);
                if peer == issue.origin || pins.cluster != policy.cluster.0 || pins.epoch != policy.trust_epoch
                    || pins.membership_epoch != issue.membership_epoch
                    || pins.target_roster_commitment1019 != pin.commitment()
                    || policy.peer_keys.get(&peer) != Some(&kernel_auth::key_id(&pins.sender_key))
                    || lane.receiver.verifying_key().to_bytes() != pins.receiver_key
                    || configured.insert(peer, lane).is_some() {
                    return Err(denied("source custody lane is not uniquely bound to original resource and peer"));
                }
            }
            if configured.is_empty() { return Err(denied("source custody requires current peer lanes")); }
            let custody = kd::SourceCustody1011::acquire(&source_path)?;
            let runtime = DurableRuntime::open_rowless_authority(&source_path)?;
            let membership = runtime.replication_membership562()?.ok_or_else(|| denied("source custody membership missing"))?;
            let configured_peers = configured.keys().copied().chain(std::iter::once(issue.origin)).collect::<std::collections::BTreeSet<_>>();
            if membership.epoch != issue.membership_epoch || membership.members != configured_peers
                || policy.peer_keys.keys().copied().collect::<std::collections::BTreeSet<_>>() != configured_peers
                || !runtime.replication_native_source_birth_witness859(&signed)?
                || runtime.replication_original_source_owner_closure917(&trust, &issue)?.is_none() {
                return Err(denied("source custody requires exact native source and all current peer lanes"));
            }
            let value = Self { root, uid, root_identity, source_identity, owner_identity, runtime, custody,
                lanes: configured, witnesses, enrollment, generation, trust, policy, signed, issue, source, issuer };
            value.verify_root()?;
            // Validate the independently enrolled witnesses before any local
            // provisioning. Reattachment never recreates a missing source.
            let cohort = value.observe_cohort()?;
            if provision {
                if cohort.iter().any(|receipt| receipt.phase != kd::WsfrPhase982::Open) {
                    return Err(denied("source custody cannot provision a closed reader cohort"));
                }
                for lane in value.lanes.values() {
                    value.runtime.provision_independent_replication_lane1023(&lane.client, &lane.receiver)?;
                }
            }
            value.pending_lane()?;
            Ok(value)
        }

        fn verify_root(&self) -> Result<(), RuntimeRecoveryError> {
            if dedicated_uid()? != self.uid { return Err(denied("source custody UID changed")); }
            verify_ancestors(&self.root, self.uid)?;
            if private_dir(&self.root, self.uid)? != self.root_identity
                || private_dir(&self.root.join("source"), self.uid)? != self.source_identity
                || private_dir(&self.root.join("owner"), self.uid)? != self.owner_identity {
                return Err(denied("source custody namespace identity changed"));
            }
            Ok(())
        }

        fn pending_lane(&self) -> Result<Option<kd::ReplicaId>, RuntimeRecoveryError> {
            self.verify_root()?;
            let store = self.runtime.durability.lock().map_err(|_| kd::DurabilityError::Poisoned)?;
            let mut pending = None;
            for (peer, lane) in &self.lanes {
                if !store.verify_source_custody_lane1026(&self.custody, &self.signed, &self.trust,
                    &self.policy, &lane.client, &lane.receiver)? {
                    if pending.replace(*peer).is_some() {
                        return Err(denied("source custody has multiple unresolved independent lanes"));
                    }
                }
            }
            Ok(pending)
        }

        fn require_current(&self) -> Result<(), RuntimeRecoveryError> {
            if self.pending_lane()?.is_some() {
                return Err(denied("source custody requires exact independent prefix repair"));
            }
            Ok(())
        }

        fn witness_views(&self) -> Vec<kd::WsfrWitness982<'_>> {
            self.witnesses.iter().map(|w| kd::WsfrWitness982 {
                external: &w.external, trust: &w.trust, pinned_signer: w.signer,
            }).collect()
        }

        fn observe_cohort(&self) -> Result<Vec<kd::WsfrReceipt982>, RuntimeRecoveryError> {
            self.verify_root()?;
            Ok(kd::observe_witness_source1026(&self.witness_views(), &self.enrollment,
                self.source, &self.issuer, self.generation.pinned_authority_key())?)
        }

        fn require_open_cohort(&self) -> Result<(), RuntimeRecoveryError> {
            if self.observe_cohort()?.iter().any(|r| r.phase != kd::WsfrPhase982::Open) {
                return Err(denied("source custody reader admission is independently closed"));
            }
            Ok(())
        }

        fn peer<'a>(&self, frame: &'a kd::SignedReplicationTransportFrame)
            -> Result<(&'a kd::SignedReplicationPeerEvidence, &StrictSourceLane1026), RuntimeRecoveryError> {
            let mut ingress = kd::ReplicationTransportIngress::new();
            ingress.accept(&self.policy, &self.trust, frame)?;
            let lane = self.lanes.get(&frame.frame.sender).ok_or_else(|| denied("source custody peer lane missing"))?;
            let kd::ReplicationTransportPayload::PeerEvidence(peer) = &frame.frame.payload else {
                return Err(denied("source custody requires exact source peer evidence"));
            };
            let source = match &peer.evidence {
                kd::ReplicationPeerEvidence::ReaderCapability970(v) => v.source,
                kd::ReplicationPeerEvidence::ReaderRelease970(v) => v.admission.source,
                kd::ReplicationPeerEvidence::InstalledSource(v) => v.source,
                kd::ReplicationPeerEvidence::HistoricalOwnerAck923(v) => v.source,
                _ => return Err(denied("source custody rejects unrelated peer operation")),
            };
            if source != self.issue { return Err(denied("source custody peer evidence names another source")); }
            Ok((peer, lane))
        }

        fn commit(&mut self, frame: &kd::SignedReplicationTransportFrame, repair: bool) -> Result<(), RuntimeRecoveryError> {
            let pending = self.pending_lane()?;
            if (repair && pending != Some(frame.frame.sender)) || (!repair && pending.is_some()) {
                return Err(denied("source custody requires explicit exact-next repair before admission"));
            }
            let (peer, lane) = self.peer(frame)?;
            if matches!(peer.evidence, kd::ReplicationPeerEvidence::ReaderCapability970(_)) && !repair {
                self.require_open_cohort()?;
            }
            if matches!(peer.evidence, kd::ReplicationPeerEvidence::HistoricalOwnerAck923(_)) {
                if repair {
                    self.runtime.replication_recover_native_historical_ack1025(&self.trust, frame, &lane.client, &lane.receiver)?;
                } else {
                    self.runtime.replication_commit_native_historical_ack1025(&self.trust, frame, &lane.client, &lane.receiver)?;
                }
            } else if repair {
                let mut store = self.runtime.durability.lock().map_err(|_| kd::DurabilityError::Poisoned)?;
                store.recover_next_ordinary_transport1016(&self.trust, frame, &lane.client, &lane.receiver)?;
            } else {
                self.runtime.commit_independent_replication_transport1023(&self.trust, frame, &lane.client, &lane.receiver)?;
            }
            self.require_current()
        }

        // The signed reader grant selects a stable, domain-separated journal,
        // never a path from the RPC. One exact export execution per grant.
        fn export_slot(&self, frame: &kd::SignedReplicationTransportFrame, create: bool)
            -> Result<(PathBuf, [u8;32]), RuntimeRecoveryError> {
            use std::os::unix::fs::DirBuilderExt;
            let (peer, lane) = self.peer(frame)?;
            if !matches!(peer.evidence, kd::ReplicationPeerEvidence::ReaderCapability970(_)) {
                return Err(denied("source export requires a signed reader grant"));
            }
            let grant = kernel_auth::sha256(&[b"CFMD/SOURCE-CUSTODY-EXPORT/1026/V1\0".as_slice(),
                &lane.client.pins.target_roster_commitment1019, &peer.signature].concat()).0;
            let name = grant.iter().map(|b| format!("{b:02x}")).collect::<String>();
            let owner = self.root.join("owner");
            let path = owner.join(name);
            if create {
                match std::fs::DirBuilder::new().mode(0o700).create(&path) {
                    Ok(()) => std::fs::File::open(&owner).and_then(|f| f.sync_all()).map_err(io_error)?,
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {},
                    Err(e) => return Err(io_error(e)),
                }
            }
            private_dir(&path, self.uid)?;
            Ok((path, grant))
        }

        fn export(&mut self, frame: &kd::SignedReplicationTransportFrame, writer: &mut impl Write)
            -> Result<(), RuntimeRecoveryError> {
            self.require_current()?;
            self.require_open_cohort()?;
            let (peer, _) = self.peer(frame)?;
            {
                let store = self.runtime.durability.lock().map_err(|_| kd::DurabilityError::Poisoned)?;
                store.require_source_reader971(&self.issue, peer)?;
            }
            let (journal, grant) = self.export_slot(frame, true)?;
            let (session, _) = kd::WsfrSourceExportSession985::register_journaled1005(
                &self.witness_views(), &self.enrollment, &self.trust, &self.policy, &self.signed,
                self.issuer.clone(), grant, &journal, &self.generation,
            )?;
            self.runtime.replication_write_native_generation_wire_held1026(&self.issue, peer, session,
                &self.custody, writer)?;
            self.verify_root()?;
            Ok(())
        }

        fn resume_release(&mut self, frame: &kd::SignedReplicationTransportFrame)
            -> Result<(), RuntimeRecoveryError> {
            self.require_current()?;
            let (journal, grant) = self.export_slot(frame, false)?;
            // This accepts only the original durable successful execution's
            // Release intent; it cannot manufacture completion for a failed read.
            kd::WsfrSourceExportSession985::resume_release1006(&self.witness_views(), &self.enrollment,
                &self.trust, &self.policy, &self.signed, &self.issuer, grant, &journal, &self.generation)?;
            Ok(())
        }

        /// Trusted control-plane operation, not a client RPC. The sole issuer
        /// serializes this with admission/export. A partially frozen cohort or
        /// unavailable authority fails closed on every new reader admission.
        pub fn freeze_reader_admission1026(&mut self) -> Result<(), RuntimeRecoveryError> {
            self.require_current()?;
            let before = self.observe_cohort()?;
            if before.iter().any(|r| r.phase == kd::WsfrPhase982::Retired) {
                return Err(denied("source custody cannot freeze a retired cohort"));
            }
            kd::freeze_witness_source982(&self.witness_views(), &self.enrollment, self.source, &self.issuer)?;
            if self.observe_cohort()?.iter().any(|r| r.phase != kd::WsfrPhase982::Frozen) {
                return Err(denied("source custody freeze is not confirmed by entire cohort"));
            }
            Ok(())
        }

        /// Retires only the known read cohort, not historical inverse, source
        /// physical ownership or the original WAL. No permit escapes to a client.
        pub fn retire_reader_cohort1026(&mut self) -> Result<kd::WsfrRetirementProof982, RuntimeRecoveryError> {
            self.require_current()?;
            {
                let store = self.runtime.durability.lock().map_err(|_| kd::DurabilityError::Poisoned)?;
                if !store.source_reader_drain1026(&self.issue) {
                    return Err(denied("source custody known reader roster is not drained"));
                }
            }
            if self.observe_cohort()?.iter().any(|r| r.phase == kd::WsfrPhase982::Open || r.live_intents != 0) {
                return Err(denied("source custody independent read cohort is not frozen and drained"));
            }
            let proof = kd::retire_witness_source982(&self.witness_views(), &self.enrollment, self.source, &self.issuer)?;
            if self.observe_cohort()?.iter().any(|r| r.phase != kd::WsfrPhase982::Retired || r.live_intents != 0) {
                return Err(denied("source custody cohort retirement not confirmed"));
            }
            Ok(proof)
        }

        /// EOF-delimited request: O ordinary/ACK commit, R exact retained repair,
        /// E source export, L resume an already durable Release, S current status.
        /// E returns the unchanged native wire followed by one status byte; a
        /// client MUST strip and check that final byte before native ingestion.
        /// No source paths, raw signer, arbitrary Release or writer FD cross IPC.
        pub fn serve_one(&mut self, listener: &UnixListener) -> Result<(), RuntimeRecoveryError> {
            let (mut stream, _) = listener.accept().map_err(io_error)?;
            stream.set_read_timeout(Some(Duration::from_secs(10))).map_err(io_error)?;
            stream.set_write_timeout(Some(Duration::from_secs(10))).map_err(io_error)?;
            let result = (|| {
                self.verify_root()?;
                let mut op = [0;1];
                stream.read_exact(&mut op).map_err(io_error)?;
                if op[0] == b'S' {
                    let mut extra = [0;1];
                    if stream.read(&mut extra).map_err(io_error)? != 0 { return Err(denied("source custody status trailing bytes")); }
                    return self.require_current();
                }
                if !matches!(op[0], b'O'|b'R'|b'E'|b'L') { return Err(denied("unknown source custody operation")); }
                // All supported evidence variants have fixed, small canonical
                // wire representations. Bound before parsing or allocation.
                let mut bytes = Vec::new();
                (&mut stream).take(8193).read_to_end(&mut bytes).map_err(io_error)?;
                if bytes.len() > 8192 { return Err(denied("source custody peer request too large")); }
                let frame = kd::decode_signed_replication_transport_frame(&bytes)?;
                if kd::encode_signed_replication_transport_frame(&frame)? != bytes {
                    return Err(denied("source custody noncanonical peer request"));
                }
                match op[0] {
                    b'O' => self.commit(&frame, false),
                    b'R' => self.commit(&frame, true),
                    b'E' => self.export(&frame, &mut stream),
                    b'L' => self.resume_release(&frame),
                    _ => unreachable!(),
                }
            })();
            stream.write_all(&[u8::from(result.is_ok())]).map_err(io_error)?;
            Ok(())
        }
    }

}
#[cfg(target_os="linux")]
pub use strict_custody1022::{StrictNativeCustodyService1022,StrictCustodyWitness1022,StrictNativeSourceCustodyService1026,StrictSourceLane1026};
