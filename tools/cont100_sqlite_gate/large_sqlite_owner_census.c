#define main cont1051_original_main
#include "sqlite_scalar_effect1051.c"
#undef main
#include <unistd.h>
static void resident(const char*p,const char*kind,const char*path,const char**keys,size_t n){
 FILE*f=fopen(path,"r");if(!f)return;
 char buf[1024];
 while(fgets(buf,sizeof buf,f)){
  for(size_t i=0;i<n;i++){
   size_t len=strlen(keys[i]);
   if(!strncmp(buf,keys[i],len)&&buf[len]==':'){
    int64_t value=strtoll(buf+len+1,NULL,10);
    printf("EXACT_PROC,%s,%s,%s,%" PRId64 "\n",p,kind,keys[i],value);break;
   }
  }
 }
 fclose(f);
}
static void event(const char *k,const char *p){
 printf("EVENT,%s,%s\n",k,p);
 if(!strcmp(k,"end")){
  sqlite3_int64 cur=0,hi=0;
  check(sqlite3_status64(SQLITE_STATUS_MEMORY_USED,&cur,&hi,0),SQLITE_OK);
  printf("SQLITE_LIVE,%s,%" PRId64 ",%" PRId64 "\n",p,(int64_t)cur,(int64_t)hi);
  if(db){
   int cache=0,x=0;
   check(sqlite3_db_status(db,SQLITE_DBSTATUS_CACHE_USED,&cache,&x,0),SQLITE_OK);
   printf("SQLITE_CACHE,%s,%d\n",p,cache);
  }
  const char* status[]={"VmRSS","VmHWM","RssAnon","RssFile","RssShmem"};
  const char* smaps[]={"Rss","Pss","Pss_Anon","Pss_File","Pss_Shmem","Anonymous","Private_Dirty"};
  const char* io[]={"rchar","wchar","read_bytes","write_bytes"};
  resident(p,"status","/proc/self/status",status,sizeof status/sizeof status[0]);
  resident(p,"smaps","/proc/self/smaps_rollup",smaps,sizeof smaps/sizeof smaps[0]);
  resident(p,"io","/proc/self/io",io,sizeof io/sizeof io[0]);
 }
 fflush(stdout);
}
static int64_t count_items(void){sqlite3_stmt*s=prepare("SELECT count(*) FROM items");check(sqlite3_step(s),SQLITE_ROW);int64_t n=sqlite3_column_int64(s,0);done(s);return n;}
static void verify_large(int64_t n,int count){
 int64_t ids[5]={1,n/4>0?n/4:1,n/2>0?n/2:1,n>10?n-10:1,n};
 for(int i=0;i<5;i++){int64_t v=point(ids[i]);require(v==ids[i]%64);printf("POINT,%" PRId64 ",%" PRId64 "\n",ids[i],v);}
 if(count){int64_t z=count_items();require(z==n);printf("COUNT,%" PRId64 "\n",z);}
}
int main(int argc,char **argv){
 require(argc==4);
 const char* mode=argv[1];const char* path=argv[2];int64_t n=strtoll(argv[3],NULL,10);require(n>0&&n<=1000000);
 uint64_t started=now();struct timespec hold={0,100000000};
 event("end","baseline");
 if(!strcmp(mode,"seed")){
  event("begin","create");open_db(path,1);
  sql("CREATE TABLE items(id INTEGER PRIMARY KEY,value INTEGER NOT NULL); CREATE TABLE receipts(tx INTEGER PRIMARY KEY,revision INTEGER NOT NULL,kind INTEGER NOT NULL,id INTEGER NOT NULL,value INTEGER NOT NULL); CREATE TABLE effects(tx INTEGER NOT NULL,direction INTEGER NOT NULL,id INTEGER NOT NULL,value INTEGER NOT NULL,PRIMARY KEY(tx,direction,id)); CREATE INDEX effect_by_id ON effects(id,tx,direction); CREATE TRIGGER ins AFTER INSERT ON items BEGIN INSERT INTO effects VALUES(bench_tx(),1,new.id,new.value); END; CREATE TRIGGER del AFTER DELETE ON items BEGIN INSERT INTO effects VALUES(bench_tx(),-1,old.id,old.value); END; CREATE TRIGGER upd AFTER UPDATE ON items BEGIN INSERT INTO effects VALUES(bench_tx(),-1,old.id,old.value); INSERT INTO effects VALUES(bench_tx(),1,new.id,new.value); END");
  event("end","create");event("begin","seed");
  int64_t tx=1;
  for(int64_t first=1;first<=n;first+=128){
   begin(tx);for(int64_t id=first;id<=n&&id<first+128;id++)change("INSERT INTO items VALUES(?,?)",id,id%64,1);commit(tx++,0,first,0);
   if(tx%512==0)printf("PROGRESS,%" PRId64 ",%" PRId64 "\n",tx,first);
  }
  event("end","seed");printf("RECEIPTS,%" PRId64 "\n",tx-1);
 }else{
  require(!strcmp(mode,"reopen"));event("begin","reopen");open_db(path,0);event("end","reopen");
 }
 event("begin","steady");verify_large(n,0);nanosleep(&hold,NULL);event("end","steady");
 event("begin","verify");verify_large(n,1);event("end","verify");event("begin","close");check(sqlite3_close(db),SQLITE_OK);db=NULL;event("end","close");
 printf("COMPLETE,%" PRId64 ",%" PRIu64 "\n",n,now()-started);
 return 0;
}
