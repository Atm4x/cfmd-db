/// Shared append-only typed vocabulary for exact values wider than a word.
/// The integer symbol is private to one causal owner and stable across epochs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct ProductAtoms1142 {
    words: PersistentOrdMap<ProductAtom1142,i64>,
    atoms: PersistentOrdMap<i64,ProductAtom1142>,
}
impl ProductAtoms1142 {
    fn len(&self)->usize{self.atoms.len()}
    fn get(&self,word:i64)->Option<&ProductAtom1142>{self.atoms.get(&word)}
    fn insert(&mut self,atom:ProductAtom1142)->Result<i64,kernel_query::RelQueryError>{
        if self.words.contains_key(&atom){return Err(invalid_key_product1127());}
        let word=i64::try_from(self.len()).ok().and_then(|n|n.checked_add(1)).ok_or_else(invalid_key_product1127)?;
        self.words.insert(atom.clone(),word);self.atoms.insert(word,atom);Ok(word)
    }
    fn intern_word(owner:&mut Arc<Self>,codec:&ProductWord1142,value:&Value)->Result<i64,kernel_query::RelQueryError>{
        if let Some(word)=codec.encode(value){return Ok(word);}
        let atom=codec.atom(value).ok_or_else(invalid_key_product1127)?;
        if let Some(word)=owner.words.get(&atom){return Ok(*word);}
        Arc::make_mut(owner).insert(atom)
    }
    fn class_atom1144(&self,codec:&ProductWord1142,transform:&kernel_query::ClassTransform1144,word:i64)->Result<ProductAtom1142,kernel_query::RelQueryError>{
        let value=self.decode(codec,word).ok_or_else(invalid_key_product1127)?;
        codec.atom(&transform.normalize(&value).ok_or_else(invalid_key_product1127)?).ok_or_else(invalid_key_product1127)
    }
    fn intern_class1144(owner:&mut Arc<Self>,codec:&ProductWord1142,transform:&kernel_query::ClassTransform1144,word:i64)->Result<(),kernel_query::RelQueryError>{
        if *transform==kernel_query::ClassTransform1144::Identity{return Ok(());}
        let atom=owner.class_atom1144(codec,transform,word)?;
        if !owner.words.contains_key(&atom){Arc::make_mut(owner).insert(atom)?;}
        Ok(())
    }
    fn class_word1144(&self,codec:&ProductWord1142,transform:&kernel_query::ClassTransform1144,word:i64)->Result<i64,kernel_query::RelQueryError>{
        if *transform==kernel_query::ClassTransform1144::Identity{return Ok(word);}
        let atom=self.class_atom1144(codec,transform,word)?;
        self.words.get(&atom).copied().ok_or_else(invalid_key_product1127)
    }
    fn valid(&self,codec:&ProductWord1142,word:i64)->bool{
        if codec.is_atom(){self.get(word).is_some_and(|a|codec.accepts_atom(a))}else{codec.valid(word)}
    }
    fn decode(&self,codec:&ProductWord1142,word:i64)->Option<Value>{
        if codec.is_atom(){let a=self.get(word)?;codec.accepts_atom(a).then(||a.value())}else{codec.decode(word)}
    }
    fn encode_since(&self,previous:usize,out:&mut Vec<u8>)->Result<(),kernel_query::RelQueryError>{
        let count=self.len().checked_sub(previous).ok_or_else(invalid_key_product1127)?;history_word1129(out,count as u64);
        for i in previous..self.len(){
            let atom=self.get(i64::try_from(i).map_err(|_|invalid_key_product1127())?+1).ok_or_else(invalid_key_product1127)?;
            match atom{
                ProductAtom1142::Compound(value)=>{
                    let rows=vec![vec![value.value().clone()]];let bytes=kernel_durability::encode_checkpoint_rows(&rows).map_err(|_|invalid_key_product1127())?;
                    history_word1129(out,3);history_word1129(out,bytes.len() as u64);out.extend_from_slice(&bytes);
                }
                ProductAtom1142::Text(t)=>{history_word1129(out,0);history_word1129(out,t.len() as u64);out.extend_from_slice(t.as_bytes());}
                ProductAtom1142::LiveEntity(t,id)|ProductAtom1142::HistoricalEntity(t,id)=>{
                    history_word1129(out,if matches!(atom,ProductAtom1142::LiveEntity(..)){1}else{2});
                    out.extend_from_slice(&t.raw().to_le_bytes());out.extend_from_slice(&id.raw().to_le_bytes());
                }
            }
        }
        Ok(())
    }
    fn decode_append(owner:&mut Arc<Self>,r:&mut HistoryReader1129<'_>)->Result<(),kernel_query::RelQueryError>{
        let count=r.count(16)?;
        for _ in 0..count{
            let tag=r.word()?;
            let take=|r:&mut HistoryReader1129<'_>,len:usize|->Result<Vec<u8>,kernel_query::RelQueryError>{
                let (head,tail)=r.0.split_at_checked(len).ok_or_else(invalid_key_product1127)?;r.0=tail;Ok(head.to_vec())
            };
            let atom=match tag{
                0=>{let n=usize::try_from(r.word()?).map_err(|_|invalid_key_product1127())?;let (head,tail)=r.0.split_at_checked(n).ok_or_else(invalid_key_product1127)?;r.0=tail;ProductAtom1142::Text(std::str::from_utf8(head).map_err(|_|invalid_key_product1127())?.into())}
                1|2=>{let t=SemanticId::new(u128::from_le_bytes(take(r,16)?.try_into().map_err(|_|invalid_key_product1127())?));let id=kernel_types::EntityId::new(u128::from_le_bytes(take(r,16)?.try_into().map_err(|_|invalid_key_product1127())?));if tag==1{ProductAtom1142::LiveEntity(t,id)}else{ProductAtom1142::HistoricalEntity(t,id)}}
                3=>{let len=usize::try_from(r.word()?).map_err(|_|invalid_key_product1127())?;let (head,tail)=r.0.split_at_checked(len).ok_or_else(invalid_key_product1127)?;r.0=tail;let rows=kernel_durability::decode_checkpoint_rows(head).map_err(|_|invalid_key_product1127())?;if rows.len()!=1||rows[0].len()!=1{return Err(invalid_key_product1127());}ProductAtom1142::compound(&rows[0][0]).ok_or_else(invalid_key_product1127)?}
                _=>return Err(invalid_key_product1127()),
            };
            Arc::make_mut(owner).insert(atom)?;
        }
        Ok(())
    }
}
