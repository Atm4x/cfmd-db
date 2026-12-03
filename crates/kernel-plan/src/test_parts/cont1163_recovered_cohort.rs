#[cfg(target_os="linux")]
fn cont1163_receipt_bytes(items: &[kernel_durability::DurableRelationalCausalObservation]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for item in items {
        let r = item.forest_cohort_receipt732.unwrap();
        bytes.extend_from_slice(&r.group_commitment);
        bytes.extend_from_slice(&r.native_source1160.unwrap());
        for word in [item.observation_id,r.root_index,r.root_count,r.root_node,r.node_count] {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
    }
    bytes
}

#[cfg(target_os="linux")]
fn cont1163_read_receipts(path: &std::path::Path, formation: RevisionId, context: &SemanticContext, queries: &[RelExpr]) -> Vec<kernel_durability::DurableRelationalCausalObservation> {
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(bytes.len(),queries.len()*84);
    bytes.chunks_exact(84).zip(queries).map(|(chunk,query)| {
        let word = |i:usize| u32::from_le_bytes(chunk[64+4*i..68+4*i].try_into().unwrap());
        kernel_durability::DurableRelationalCausalObservation {
            observation_id: word(0), observed_revision: formation,
            intent_prefix: kernel_durability::DurableIntentPrefix::empty(), source_transition_epoch: Some(1),
            plan_factor_count_commitment700: None, multi_root_count_receipt703: None, mixed_count_sum_receipt707: None,
            forest_cohort_receipt732: Some(kernel_durability::DurableForestCohortReceipt732 {
                group_commitment: chunk[..32].try_into().unwrap(), native_source1160: Some(chunk[32..64].try_into().unwrap()),
                semantic_revision: context.revision(), root_index: word(1), root_count: word(2), root_node: word(3), node_count: word(4),
            }), query: query.clone(),
        }
    }).collect()
}

#[cfg(target_os="linux")]
fn cont1163_delta(context:&SemanticContext,registry:&SemanticRegistry,relation:SemanticId,value:i64)->RelationDelta {
    RelationDelta { inserted: vec![vec![Value::I64(value),Value::I64(value)]], removed: vec![], result_type: RelExpr::Scan(relation).typecheck(context,registry).unwrap() }
}

#[cfg(target_os="linux")]
#[test]
fn cont1163_recovered_worker() {
    let Some(file)=std::env::var_os("CONT1163_FILE") else { return; };
    let base=std::env::var("CONT1163_BASE").unwrap().parse::<u64>().unwrap();
    let mode=std::env::var("CONT1163_MODE").unwrap().parse::<u64>().unwrap();
    let n=std::env::var("CONT1163_N").unwrap().parse::<usize>().unwrap();
    let offset=std::env::var("CONT1163_OFFSET").unwrap().parse::<u64>().unwrap();
    let suffix=std::env::var("CONT1163_SUFFIX").unwrap().parse::<u64>().unwrap();
    let path=std::path::PathBuf::from(std::env::var_os("CONT1163_RECEIPTS").unwrap());
    let (context,registry,relations,roots,_)=cont1159_mixed_bundle(base,n,1);
    let queries=cont1160_cohort_queries(&roots);let right=relations[2];
    let formation=RevisionId::new(base+offset);let tx=ClientTransactionId::new(u128::from(base+22));
    let receipts=cont1163_read_receipts(&path,formation,&context,&queries);
    let native=cont1115_bootstrap_open(std::path::Path::new(&file),mode);
    let delta=cont1163_delta(&context,&registry,right,98);let edits=[cont1154_edit(right,&delta)];
    if std::env::var_os("CONT1163_REPLACEMENT").is_some() {
        native.retry_original_stale_cohort1163(tx,formation,context.revision(),&edits,&receipts).unwrap();
    } else {
        let source=native.snapshot().unwrap();assert_eq!(source.revision_id(),formation);
        let ids=receipts.iter().map(|item|item.observation_id).collect::<Vec<_>>();
        let issued=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&ids,&queries,&source,&registry).unwrap();
        assert_eq!(issued.iter().map(RuntimeRelationalCausalObservation::durable_observation1163).collect::<Vec<_>>(),receipts);
        for step in 0..suffix {
            let value=if step==0 {99} else {1000+step as i64};
            let intervening=cont1163_delta(&context,&registry,right,value);
            native.commit_current_schema_intent_guarded432(ClientTransactionId::new(u128::from(base+1000+step)),RevisionId::new(formation.raw()+step),context.revision(),&[cont1154_edit(right,&intervening)],&DurableModelDelta::default(),None,None,&[]).unwrap();
        }
        native.commit_mixed_revision_source_issued465(tx,&RowlessMixedRevisionTransitionRequest465{
            source_revision:formation,source_semantic_revision:context.revision(),target_revision:RevisionId::new(formation.raw()+1),
            mutations:&edits,model_delta:&DurableModelDelta::default(),client_guard_digest:None,guard_observation:None,relational_observations:&issued,
            source_handle_transport:Some(crate::runtime_impl::SourceHandleTransport508{formation:&source,coordinates:&[]}),
        }).unwrap();
    }
    panic!("missed original/replacement PREPARE killpoint");
}

#[cfg(target_os="linux")]
struct Cont1163Case {
    dir: std::path::PathBuf,
    file: std::path::PathBuf,
    receipts_path: std::path::PathBuf,
    marker: std::path::PathBuf,
    mode:u64,base:u64,n:usize,offset:u64,suffix:u64,materialized:bool,
    context:SemanticContext,registry:SemanticRegistry,relations:[SemanticId;3],
    receipts:Vec<kernel_durability::DurableRelationalCausalObservation>,
    old:Vec<(crate::PhysicalRowId,Vec<Value>)>,
    old_b1:[Vec<kernel_types::StableRowHandle>;3],
}
#[cfg(target_os="linux")]
impl Cont1163Case {
    fn new(mode:u64,n:usize,offset:u64)->Self { Self::with_options(mode,n,offset,1,false) }
    fn with_options(mode:u64,n:usize,offset:u64,suffix:u64,materialized:bool)->Self {
        let base=2_163_000+100*mode;
        let (context,registry,relations,roots,bundle)=cont1159_mixed_bundle_with_materialization1163(base,n,1,materialized);let right=relations[2];
        let dir=durable_test_dir(&format!("cont1163-{mode}-{n}-{offset}"));
        std::fs::create_dir_all(&dir).unwrap();
        let file=if mode==0{dir.join("db")}else{dir.join("db.cfmd")};
        let receipts_path=dir.join("receipts.bin");let marker=dir.join("marker");
        let storage=RuntimeStorageOptions::new(if mode==0{RuntimeDurabilityBackend::Directory}else{RuntimeDurabilityBackend::SingleFile}).with_encryption(cont1115_bootstrap_encryption(mode));
        let full=DurableRuntime::create_with_storage_options(bundle,&file,&registry,&storage).unwrap();full.checkpoint().unwrap();let native=full.into_rowless_authority().unwrap();
        for step in 0..offset {
            let delta=cont1163_delta(&context,&registry,right,97-step as i64);
            native.commit_current_schema_intent_guarded432(ClientTransactionId::new(u128::from(base+10+step)),RevisionId::new(base+step),context.revision(),&[cont1154_edit(right,&delta)],&DurableModelDelta::default(),None,None,&[]).unwrap();
        }
        let source=native.snapshot().unwrap();
        let old=source.physical_direct_root().relation(right).unwrap().ordered().unwrap();
        let old_b1=relations.map(|relation| {
            let b1=source.source_relation_b1_witness475(relation).unwrap();
            let len=source.physical_direct_root().relation(relation).unwrap().ordered().unwrap().len();
            (0..len).map(|rank|b1.occurrence_handle_at_position(rank).unwrap()).collect::<Vec<_>>()
        });
        let issued=RuntimeRelationalCausalObservation::issue_source_native_cohort1160(&[1,3,4,9,11],&cont1160_cohort_queries(&roots),&source,&registry).unwrap();
        let receipts=issued.iter().map(RuntimeRelationalCausalObservation::durable_observation1163).collect::<Vec<_>>();
        std::fs::write(&receipts_path,cont1163_receipt_bytes(&receipts)).unwrap();
        drop(issued);drop(source);drop(native);
        Self{dir,file,receipts_path,marker,mode,base,n,offset,suffix,materialized,context,registry,relations,receipts,old,old_b1}
    }
    fn formation(&self)->RevisionId { RevisionId::new(self.base+self.offset) }
    fn tx(&self)->ClientTransactionId { ClientTransactionId::new(u128::from(self.base+22)) }
    fn delta(&self)->RelationDelta { cont1163_delta(&self.context,&self.registry,self.relations[2],98) }
    fn spawn(&self,point:&str,replacement:bool,frame:Option<&str>)->std::process::Child {
        let mut command=std::process::Command::new(std::env::current_exe().unwrap());
        command.args(["--exact","tests::cont1163_recovered_worker","--nocapture"])
            .env("CONT1163_FILE",&self.file).env("CONT1163_RECEIPTS",&self.receipts_path)
            .env("CONT1163_MODE",self.mode.to_string()).env("CONT1163_BASE",self.base.to_string())
            .env("CONT1163_N",self.n.to_string()).env("CONT1163_OFFSET",self.offset.to_string()).env("CONT1163_SUFFIX",self.suffix.to_string())
            .env("CFMD_CONT1154_CRASH_TX",self.tx().raw().to_string()).env("CFMD_CONT1152_RELATION_ONLY","1")
            .env("CFMD_CONT1118_MIXED_FAULT",point).env("CFMD_CONT1118_MIXED_MARKER",&self.marker);
        if replacement {command.env("CONT1163_REPLACEMENT","1");}
        if let Some(frame)=frame {command.env("CFMD_CONT1153_REPREPARE_FAULT",frame).env("CFMD_CONT1153_REPREPARE_MARKER",&self.marker);}
        command.spawn().unwrap()
    }
    fn retry(&self,native:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>)->Result<DurableRuntimeCommitOutcome,DurableRuntimeCommitError> {
        native.retry_original_stale_cohort1163(self.tx(),self.formation(),self.context.revision(),&[cont1154_edit(self.relations[2],&self.delta())],&self.receipts)
    }
    fn reject_wrong(&self,native:&DurableRuntime<kernel_revision::RowlessRevisionCandidate>) {
        let delta=self.delta();let edits=[cont1154_edit(self.relations[2],&delta)];
        let retry=|obs:&[kernel_durability::DurableRelationalCausalObservation]|native.retry_original_stale_cohort1163(self.tx(),self.formation(),self.context.revision(),&edits,obs);
        let mut forged=self.receipts.clone();
        for item in &mut forged {
            let receipt=item.forest_cohort_receipt732.as_mut().unwrap();receipt.native_source1160.as_mut().unwrap()[0]^=1;
            let roots=self.receipts.iter().map(|item|(item.observation_id,item.forest_cohort_receipt732.unwrap().root_node,item.query.clone())).collect::<Vec<_>>();
            let manifest=kernel_durability::canonical_forest_cohort_commitment732(self.formation(),self.context.revision(),1,receipt.node_count,&roots).unwrap();
            receipt.group_commitment=kernel_durability::native_forest_cohort_commitment1160(manifest,receipt.native_source1160.unwrap());
        }
        let before=native.snapshot().unwrap().revision_id();
        assert!(retry(&forged).is_err());assert!(retry(&self.receipts[..4]).is_err());
        let mut wrong=self.receipts.clone();wrong[4].query=wrong[0].query.clone();assert!(retry(&wrong).is_err());
        wrong=self.receipts.clone();wrong.swap(0,1);assert!(retry(&wrong).is_err());
        let wrong_delta=cont1163_delta(&self.context,&self.registry,self.relations[2],96);
        assert!(native.retry_original_stale_cohort1163(self.tx(),self.formation(),self.context.revision(),&[cont1154_edit(self.relations[2],&wrong_delta)],&self.receipts).is_err());
        assert!(native.retry_original_stale_cohort1163(ClientTransactionId::new(self.tx().raw()+99),self.formation(),self.context.revision(),&edits,&self.receipts).is_err());
        assert_eq!(native.snapshot().unwrap().revision_id(),before);
    }
    fn verify(&self,head:&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>) {
        assert_eq!(head.revision_id(),RevisionId::new(self.formation().raw()+self.suffix+1));
        let actual=head.physical_direct_root().relation(self.relations[2]).unwrap().ordered().unwrap();
        assert_eq!(&actual[..self.old.len()],self.old.as_slice());assert_eq!(actual.len(),self.old.len()+self.suffix as usize+1);
        for (index,relation) in self.relations.iter().copied().enumerate() {
            let b1=head.source_relation_b1_witness475(relation).unwrap();
            let before=&self.old_b1[index];
            for (rank,&handle) in before.iter().enumerate() {assert_eq!(b1.occurrence_handle_at_position(rank),Some(handle));}
            let end=before.len()+if index==2 {self.suffix as usize+1}else{0};
            assert!(b1.occurrence_handle_at_position(end).is_none());
            for rank in before.len()..end {let handle=b1.occurrence_handle_at_position(rank).unwrap();assert!(!before.contains(&handle));}
        }
        for step in 0..self.suffix { let value=if step==0 {99} else {1000+step as i64}; assert_eq!(actual[self.old.len()+step as usize].1,vec![Value::I64(value),Value::I64(value)]); }
        assert_eq!(actual[self.old.len()+self.suffix as usize].1,vec![Value::I64(98),Value::I64(98)]);
        if self.materialized {
            let id=MaterializationId::new(u128::from(self.base+80));
            let RuntimeMaterializationState::DeferredPhysicalObservation(owner)=head.materialization(id).unwrap() else {panic!("native materialized Join owner required")};
            assert_eq!(owner.test_key_product_coordinates1127(32).unwrap().len(),self.n*self.n/2);
        }
        let mut owner=None;let mass=(self.n as i64/2).pow(3);
        for (i,receipt) in self.receipts.iter().enumerate() {
            let capsule=head.root().cont664_relational_capsule_at(head.revision_id(),receipt.observation_id).unwrap();
            let route=capsule.forest_source_route732().unwrap();assert_eq!((route.1,route.2),(i,5));
            if let Some(owner)=owner {assert_eq!(route.0,owner);} else {owner=Some(route.0);}
            assert_eq!(capsule.query(),&receipt.query);assert_eq!(capsule.revision(),self.formation());
            let key=if [0,2].contains(&i){20}else{10};let value=if [0,3].contains(&i){Value::F64Bits((mass as f64*0.5).to_bits())}else{Value::I64(mass)};
            assert_eq!(cont1157_count_rows(&capsule,&self.context,&self.registry),vec![vec![Value::I64(key),value.clone()],vec![Value::I64(key+1),value]]);
        }
    }
}

#[cfg(target_os="linux")]
fn cont1163_recovered_case(mode:u64,n:usize,offset:u64,original:&str,replacement:Option<(&str,Option<&str>)>) {
    cont1163_recovered_case_options(Cont1163Case::new(mode,n,offset),original,replacement);
}

#[cfg(target_os="linux")]
fn cont1163_recovered_case_options(case:Cont1163Case,original:&str,replacement:Option<(&str,Option<&str>)>) {
    let (mode,n,offset)=(case.mode,case.n,case.offset);
    cont1152_wait_kill(case.spawn(original,false,None),&case.marker,original);
    if let Some((point,frame))=replacement {cont1152_wait_kill(case.spawn(point,true,frame),&case.marker,frame.unwrap_or(point));}
    let cold=cont1115_bootstrap_open(&case.file,mode);
    let published=original=="after_commit"||replacement.is_some_and(|(point,_)|point=="after_commit");
    assert_eq!(cold.snapshot().unwrap().revision_id(),RevisionId::new(case.formation().raw()+case.suffix+u64::from(published)));
    case.reject_wrong(&cold);
    let before=cfmd_allocator::KernelAllocationCensus::snapshot();let start=std::time::Instant::now();
    let result=case.retry(&cold);let elapsed=start.elapsed();let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    if original=="before_prepare" {assert!(result.is_err());assert_eq!(cold.snapshot().unwrap().revision_id(),RevisionId::new(case.formation().raw()+case.suffix));}
    else {
        assert_eq!(matches!(result.unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}),published);
        case.verify(&cold.snapshot().unwrap());
        assert!(matches!(case.retry(&cold).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));
        drop(cold);let cold=cont1115_bootstrap_open(&case.file,mode);
        case.verify(&cold.snapshot().unwrap());cold.cont691_certify_cold_observations().unwrap();
        assert!(matches!(case.retry(&cold).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));case.reject_wrong(&cold);drop(cold);
        println!("CONT1163_REPREPARE mode={mode} n={n} offset={offset} suffix={} materialized={} original={original} replacement={replacement:?} retry_ms={:.3} scratch_requested={} native_requested={} physical_requested={} persistent_requested={} history_requested={} codec_requested={} native_live_before={} native_live_after={} PASS",case.suffix,case.materialized,elapsed.as_secs_f64()*1000.,after.history_scratch.requested_bytes-before.history_scratch.requested_bytes,after.native.requested_bytes-before.native.requested_bytes,after.physical.requested_bytes-before.physical.requested_bytes,after.persistent.requested_bytes-before.persistent.requested_bytes,after.history.requested_bytes-before.history.requested_bytes,after.codec.requested_bytes-before.codec.requested_bytes,before.native.live_bytes,after.native.live_bytes);
        std::fs::remove_dir_all(&case.dir).unwrap();return;
    }
    drop(cold);std::fs::remove_dir_all(&case.dir).unwrap();
    println!("CONT1163_NO_PREPARE mode={mode} offset={offset} PASS");
}

#[cfg(target_os="linux")]
#[test]
fn cont1163_recovered_boundaries() {
    for mode in 0..3 {for (offset,point) in [(0,"before_prepare"),(1,"after_prepare"),(0,"after_commit")] {cont1163_recovered_case(mode,4,offset,point,None);}}
}
#[cfg(target_os="linux")]
#[test]
fn cont1163_atomic_reprepare_matrix() {
    for mode in 0..3 {for (index,frame) in ["before_write","torn_body","torn_root","after_sync"].into_iter().enumerate(){cont1163_recovered_case(mode,4,(index%2)as u64,"after_prepare",Some(("disabled",Some(frame))));}
        for point in ["after_prepare","after_commit"]{cont1163_recovered_case(mode,4,1,"after_prepare",Some((point,None)));}
    }
}
#[cfg(target_os="linux")]
#[test]
fn cont1163_recovered_n4096() {cont1163_recovered_case(0,4096,1,"after_prepare",None);}

#[cfg(target_os="linux")]
#[test]
fn cont1163_recovered_lease_matrix() {
    for mode in 0..3 {for staged in [false,true] {
        let case=Cont1163Case::new(mode,4,u64::from(staged));let [a,left,right]=case.relations;let base=case.base;let context=&case.context;
        cont1152_wait_kill(case.spawn("after_prepare",false,None),&case.marker,"original PREPARE");
        let cold=cont1115_bootstrap_open(&case.file,mode);
        let mut target=context.clone();target.schema=Schema::new(SchemaRevisionId::new(base+1));
        for (index,relation) in case.relations.into_iter().enumerate(){let def=context.schema.relation(relation).unwrap().clone();let ids=(0..def.columns.len()).map(|column|sid(base+30+index as u64*4+column as u64)).collect();target.schema.define_relation_with_column_ids(def,ids).unwrap();}
        let program=kernel_transport::SchemaMigrationProgram::new(target.clone(),vec![],vec![
            kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:a,transform:RelExpr::Scan(a)}),
            kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:left,transform:RelExpr::FilterEqConst{input:Box::new(RelExpr::Scan(left)),column:0,value:Value::I64(10),equivalence:sid(base+1)}}),
            kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite{target_relation:right,transform:RelExpr::Union{left:Box::new(RelExpr::Scan(right)),right:Box::new(RelExpr::Scan(right))}}),
        ]);
        let complement=DurableMigrationComplement::from_capsule(kernel_lens::ComplementCapsule{source_schema:context.schema.revision,target_schema:target.schema.revision,lens_spec:kernel_lens::LensSpecId(sid(base+2)),semantic_pins:kernel_lens::SemanticManifestId(sid(base+3)),encoding_version:1,complement:Value::Unit},kernel_lens::ComplementRetention::Forever);
        let mut attempts=0;let mut charge=None;
        cold.test_migrate_schema_progress_mode1115(ClientTransactionId::new(u128::from(base+40)),context,&program,&complement,5,staged,|attempt,_|{
            attempts+=1;if attempt!=0{return;}
            let before=cold.test_lease_remaining1098().unwrap();assert_eq!(cold.test_lease_building_i0005(),Some(!staged));
            case.reject_wrong(&cold);assert_eq!(cold.test_lease_remaining1098(),Some(before));
            let result=case.retry(&cold);assert!(matches!(result,Ok(DurableRuntimeCommitOutcome::Committed(_))),"recovered lease: {result:?}");
            let after=cold.test_lease_remaining1098().expect("recovered retry retains lease");assert_eq!(after.0,before.0-1);assert!(after.1<before.1&&after.2<before.2&&after.3<before.3);charge=Some((before.2-after.2,before.3-after.3));
            case.verify(&cold.snapshot().unwrap());assert!(matches!(case.retry(&cold).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));assert_eq!(cold.test_lease_remaining1098(),Some(after));
        }).unwrap();
        assert_eq!(attempts,2);let head=cold.snapshot().unwrap();assert_eq!(head.source_semantic_context460(),&target);
        let rows=head.physical_direct_root().relation(right).unwrap().ordered().unwrap();assert_eq!(rows.len(),2*(case.old.len()+2));drop(head);drop(cold);
        let cold=cont1115_bootstrap_open(&case.file,mode);cold.cont691_certify_cold_observations().unwrap();assert_eq!(cold.snapshot().unwrap().physical_direct_root().relation(right).unwrap().ordered().unwrap(),rows);
        assert!(matches!(case.retry(&cold).unwrap(),DurableRuntimeCommitOutcome::AlreadyCommitted{..}));drop(cold);std::fs::remove_dir_all(&case.dir).unwrap();
        println!("CONT1163_RECOVERED_LEASE mode={mode} staged={staged} charge={charge:?} PASS");
    }}
}

#[cfg(target_os="linux")]
#[test]
fn cont1163_recovered_deeper_materialized() {
    for mode in 0..3 { cont1163_recovered_case_options(Cont1163Case::with_options(mode,4,4,5,true),"after_prepare",Some(("after_prepare",None))); }
}
