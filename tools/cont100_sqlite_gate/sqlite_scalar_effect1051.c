#define _POSIX_C_SOURCE 200809L
#include <sqlite3.h>
#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <string.h>

static sqlite3 *db;
static int64_t active_tx;
static void check(int rc,int expected){if(rc!=expected){fprintf(stderr,"SQLite rc=%d expected=%d: %s\n",rc,expected,db?sqlite3_errmsg(db):"open failed");exit(1);}}
static void require(int predicate){if(!predicate){fprintf(stderr,"reference invariant failed\n");exit(2);}}
static void sql(const char *q){check(sqlite3_exec(db,q,NULL,NULL,NULL),SQLITE_OK);}
static sqlite3_stmt *prepare(const char *q){sqlite3_stmt *s=NULL;check(sqlite3_prepare_v2(db,q,-1,&s,NULL),SQLITE_OK);return s;}
static void bind(sqlite3_stmt *s,int i,int64_t x){check(sqlite3_bind_int64(s,i,x),SQLITE_OK);}
static void done(sqlite3_stmt *s){check(sqlite3_step(s),SQLITE_DONE);check(sqlite3_finalize(s),SQLITE_OK);}
static void change(const char *q,int64_t a,int64_t b,int two){sqlite3_stmt *s=prepare(q);bind(s,1,a);if(two)bind(s,2,b);done(s);require(sqlite3_changes(db)==1);}
static uint64_t now(void){struct timespec t;require(clock_gettime(CLOCK_MONOTONIC,&t)==0);return (uint64_t)t.tv_sec*1000000000+t.tv_nsec;}
static void sample(const char *op,int64_t c,uint64_t p){printf("SAMPLE,%s,%" PRId64 ",%" PRIu64 "\n",op,c,now()-p);}
static void tx_function(sqlite3_context *ctx,int n,sqlite3_value **v){(void)n;(void)v;sqlite3_result_int64(ctx,active_tx);}
static void open_db(const char *path,int create){check(sqlite3_open_v2(path,&db,SQLITE_OPEN_READWRITE|(create?SQLITE_OPEN_CREATE:0),NULL),SQLITE_OK);check(sqlite3_db_config(db,SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE,1,NULL),SQLITE_OK);sql("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA wal_autocheckpoint=0");check(sqlite3_create_function_v2(db,"bench_tx",0,SQLITE_UTF8,NULL,tx_function,NULL,NULL,NULL),SQLITE_OK);}
static void begin(int64_t tx){active_tx=tx;sql("BEGIN IMMEDIATE");}
static void commit(int64_t tx,int64_t kind,int64_t id,int64_t value){sqlite3_stmt *s=prepare("INSERT INTO receipts VALUES(?,?,?,?,?)");bind(s,1,tx);bind(s,2,tx);bind(s,3,kind);bind(s,4,id);bind(s,5,value);done(s);sql("COMMIT");}
static int64_t point(int64_t id){sqlite3_stmt *s=prepare("SELECT value FROM items WHERE id=?");bind(s,1,id);check(sqlite3_step(s),SQLITE_ROW);int64_t v=sqlite3_column_int64(s,0);done(s);return v;}
static void retry(int64_t tx,int64_t id,int64_t value){sqlite3_stmt *s=prepare("SELECT revision,kind,id,value FROM receipts WHERE tx=?");bind(s,1,tx);check(sqlite3_step(s),SQLITE_ROW);require(sqlite3_column_int64(s,0)==tx&&sqlite3_column_int64(s,1)==2&&sqlite3_column_int64(s,2)==id&&sqlite3_column_int64(s,3)==value);done(s);}
struct record{int64_t a,b,c,d;};
struct records{struct record *p;size_t len,cap;};
static void push(struct records *r,struct record value){if(r->len==r->cap){r->cap=r->cap?2*r->cap:16;r->p=realloc(r->p,r->cap*sizeof(*r->p));require(r->p!=NULL);}r->p[r->len++]=value;}
static struct records collect(sqlite3_stmt *s,int cols){struct records rows={0};int rc;while((rc=sqlite3_step(s))==SQLITE_ROW){struct record r={0};r.a=sqlite3_column_int64(s,0);if(cols>1)r.b=sqlite3_column_int64(s,1);if(cols>2)r.c=sqlite3_column_int64(s,2);if(cols>3)r.d=sqlite3_column_int64(s,3);push(&rows,r);}check(rc,SQLITE_DONE);check(sqlite3_finalize(s),SQLITE_OK);return rows;}
static void emit_rows(const char *prefix,int64_t cycle,struct records rows){for(size_t i=0;i<rows.len;i++)printf("%s,%" PRId64 ",%" PRId64 ",%" PRId64 "\n",prefix,cycle,rows.p[i].a,rows.p[i].b);free(rows.p);}
static void drain(int64_t tx){uint64_t p=now();sqlite3_stmt *s=prepare("SELECT direction,id,value FROM effects WHERE tx=? ORDER BY direction,id,value");bind(s,1,tx);struct records r=collect(s,3);sample("delta",tx,p);require(r.len>0);for(size_t i=0;i<r.len;i++)printf("DELTA,%" PRId64 ",%" PRId64 ",%" PRId64 ",%" PRId64 "\n",tx,r.p[i].a,r.p[i].b,r.p[i].c);free(r.p);}
static void inverse(int64_t tx,int64_t prior){sqlite3_stmt *s=prepare("SELECT direction,id,value FROM effects WHERE tx=? ORDER BY direction,id,value");bind(s,1,prior);struct records r=collect(s,3);require(r.len==1);begin(tx);struct record x=r.p[0];if(x.a==1){require(point(x.b)==x.c);change("DELETE FROM items WHERE id=?",x.b,0,0);}else{require(x.a==-1);change("INSERT INTO items VALUES(?,?)",x.b,x.c,1);}commit(tx,5,prior,0);free(r.p);}
int main(int argc,char **argv){
    require(argc==4);int64_t n=atoll(argv[2]),cycles=atoll(argv[3]),tx=1;require(n>=128&&n<=1000000000&&cycles>0&&cycles<=1000000000);
    fprintf(stderr,"SQLite %s; WAL/FULL; no autocheckpoint or close checkpoint; durable scalar effects and receipts\n",sqlite3_libversion());for(int i=0;sqlite3_compileoption_get(i);i++)fprintf(stderr,"%s\n",sqlite3_compileoption_get(i));
    open_db(argv[1],1);sql("CREATE TABLE items(id INTEGER PRIMARY KEY,value INTEGER NOT NULL); CREATE TABLE receipts(tx INTEGER PRIMARY KEY,revision INTEGER NOT NULL,kind INTEGER NOT NULL,id INTEGER NOT NULL,value INTEGER NOT NULL); CREATE TABLE effects(tx INTEGER NOT NULL,direction INTEGER NOT NULL,id INTEGER NOT NULL,value INTEGER NOT NULL,PRIMARY KEY(tx,direction,id)); CREATE INDEX effect_by_id ON effects(id,tx,direction); CREATE TRIGGER ins AFTER INSERT ON items BEGIN INSERT INTO effects VALUES(bench_tx(),1,new.id,new.value); END; CREATE TRIGGER del AFTER DELETE ON items BEGIN INSERT INTO effects VALUES(bench_tx(),-1,old.id,old.value); END; CREATE TRIGGER upd AFTER UPDATE ON items BEGIN INSERT INTO effects VALUES(bench_tx(),-1,old.id,old.value); INSERT INTO effects VALUES(bench_tx(),1,new.id,new.value); END");
    uint64_t p=now();for(int64_t first=1;first<=n;first+=128){begin(tx);for(int64_t id=first;id<=n&&id<first+128;id++)change("INSERT INTO items VALUES(?,?)",id,id%64,1);commit(tx++,0,first,0);}sample("seed",0,p);int64_t seed_tx=tx-1;
    p=now();struct records init=collect(prepare("SELECT id,value FROM items"),2);require(init.len==(size_t)n);free(init.p);sample("watch_init",0,p);
    for(int64_t c=0;c<cycles;c++){
        int64_t key=(int64_t)(((uint64_t)c*2654435761ULL)%(uint64_t)n)+1,key2=key%n+1,temp=n+2*c+1,temp2=temp+1;
        p=now();int64_t v=point(key);sample("point",c,p);printf("POINT,%" PRId64 ",%" PRId64 ",%" PRId64 "\n",c,key,v);
        p=now();struct records filtered=collect(prepare("SELECT id,value FROM items WHERE value BETWEEN 12 AND 15 ORDER BY id"),2);sample("filter",c,p);emit_rows("FILTER",c,filtered);
        p=now();struct records top=collect(prepare("SELECT id,value FROM items WHERE value >= (SELECT value FROM items ORDER BY value DESC LIMIT 1 OFFSET 2) ORDER BY id"),2);sample("top",c,p);emit_rows("TOP",c,top);
        p=now();begin(tx);change("INSERT INTO items VALUES(?,?)",temp,-temp,1);commit(tx,1,temp,-temp);sample("insert",c,p);drain(tx++);
        p=now();begin(tx);change("UPDATE items SET value=? WHERE id=?",1000000000+c,key,1);commit(tx,2,key,1000000000+c);sample("update",c,p);p=now();retry(tx,key,1000000000+c);sample("retry",c,p);drain(tx++);
        p=now();begin(tx);change("INSERT INTO items VALUES(?,?)",temp2,-temp2,1);change("UPDATE items SET value=? WHERE id=?",2000000000+c,key2,1);change("DELETE FROM items WHERE id=?",temp,0,0);commit(tx,3,key2,2000000000+c);sample("mixed",c,p);drain(tx++);
        p=now();begin(tx);change("DELETE FROM items WHERE id=?",temp2,0,0);commit(tx,4,temp2,0);sample("delete",c,p);drain(tx++);
        p=now();inverse(tx,tx-1);sample("inverse",c,p);drain(tx++);p=now();inverse(tx,tx-1);sample("redo",c,p);drain(tx++);
    }
    p=now();sqlite3_stmt *past=prepare("SELECT direction,value FROM effects WHERE id=1 AND tx<=? ORDER BY tx DESC,direction DESC LIMIT 1");bind(past,1,seed_tx);check(sqlite3_step(past),SQLITE_ROW);require(sqlite3_column_int64(past,0)==1);int64_t old=sqlite3_column_int64(past,1);done(past);sample("history_point",0,p);printf("PAST,1,%" PRId64 "\n",old);
    check(sqlite3_close(db),SQLITE_OK);db=NULL;p=now();open_db(argv[1],0);(void)point(1);sample("reopen",0,p);
    struct records state=collect(prepare("SELECT id,value FROM items ORDER BY id"),2);for(size_t i=0;i<state.len;i++)printf("STATE,%" PRId64 ",%" PRId64 "\n",state.p[i].a,state.p[i].b);free(state.p);
    p=now();struct records receipts=collect(prepare("SELECT tx,revision FROM receipts ORDER BY tx"),2);struct records effects=collect(prepare("SELECT tx,direction,id,value FROM effects ORDER BY tx,direction,id,value"),4);sample("history",0,p);require(receipts.len==(size_t)(tx-1));size_t e=0;for(size_t i=0;i<receipts.len;i++){printf("RECEIPT,%" PRId64 ",%" PRId64 "\n",receipts.p[i].a,receipts.p[i].b);while(e<effects.len&&effects.p[e].a==receipts.p[i].a){struct record r=effects.p[e++];printf("EFFECT,%" PRId64 ",%" PRId64 ",%" PRId64 ",%" PRId64 "\n",r.a,r.b,r.c,r.d);}}require(e==effects.len);free(receipts.p);free(effects.p);check(sqlite3_close(db),SQLITE_OK);return 0;
}
