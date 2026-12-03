#define _POSIX_C_SOURCE 200809L
#include <sqlite3.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <time.h>
#include <assert.h>

static sqlite3 *db;
static sqlite3_int64 tx;
static uint64_t ns(void){struct timespec ts;clock_gettime(CLOCK_MONOTONIC,&ts);return (uint64_t)ts.tv_sec*1000000000ull+ts.tv_nsec;}
static void fail(const char *where){fprintf(stderr,"%s: %s\n",where,sqlite3_errmsg(db));exit(1);}
static void sql(const char *q){if(sqlite3_exec(db,q,0,0,0)!=SQLITE_OK)fail(q);}
static sqlite3_stmt *prepare(const char*q){sqlite3_stmt*s=0;if(sqlite3_prepare_v2(db,q,-1,&s,0)!=SQLITE_OK)fail(q);return s;}
static void done(sqlite3_stmt*s){if(sqlite3_step(s)!=SQLITE_DONE)fail("write");if(sqlite3_finalize(s)!=SQLITE_OK)fail("finalize");}
static void current_tx(sqlite3_context*c,int argc,sqlite3_value**argv){(void)argc;(void)argv;sqlite3_result_int64(c,tx);}
static void open_db(const char*path){if(sqlite3_open(path,&db)!=SQLITE_OK)fail("open");if(sqlite3_db_config(db,SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE,1,0)!=SQLITE_OK)fail("no ckpt");if(sqlite3_create_function_v2(db,"current_tx",0,SQLITE_UTF8,0,current_tx,0,0,0)!=SQLITE_OK)fail("function");sql("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA wal_autocheckpoint=0;");}
static void close_db(void){if(sqlite3_close(db)!=SQLITE_OK)fail("close");db=0;}
static void begin(void){sql("BEGIN IMMEDIATE");}
static void commit(void){sqlite3_stmt*s=prepare("INSERT INTO receipts VALUES(?)");sqlite3_bind_int64(s,1,tx);done(s);sql("COMMIT");tx++;}
static void insert(char side,int g,int upper,int v){char query[64],k[32];snprintf(query,sizeof(query),"INSERT INTO %c(k,v) VALUES(?,?)",side);snprintf(k,sizeof(k),"%c%d",upper?'K':'k',g);sqlite3_stmt*s=prepare(query);sqlite3_bind_text(s,1,k,-1,SQLITE_TRANSIENT);sqlite3_bind_int64(s,2,v);done(s);}
static void delete_fifo(char side,int g,int v){char query[256],k[32];snprintf(query,sizeof(query),"DELETE FROM %c WHERE occ=(SELECT occ FROM %c WHERE k=? COLLATE NOCASE AND v=? ORDER BY occ LIMIT 1)",side,side);snprintf(k,sizeof(k),"k%d",g);sqlite3_stmt*s=prepare(query);sqlite3_bind_text(s,1,k,-1,SQLITE_TRANSIENT);sqlite3_bind_int64(s,2,v);done(s);if(sqlite3_changes(db)!=1)fail("fifo count");}
static void sample(const char*op,int c,uint64_t started){printf("SAMPLE,%s,%d,%llu\n",op,c,(unsigned long long)(ns()-started));}
typedef struct{char k[32],r[32];sqlite3_int64 v,w;} Row;
static void query(const char*op,int c,const char*q,int cols){uint64_t started=ns();sqlite3_stmt*s=prepare(q);size_t len=0,cap=0;Row*rows=0;int rc;while((rc=sqlite3_step(s))==SQLITE_ROW){if(len==cap){cap=cap?cap*2:64;Row*new_rows=realloc(rows,cap*sizeof(Row));if(!new_rows)exit(1);rows=new_rows;}Row*r=rows+len++;snprintf(r->k,sizeof(r->k),"%s",sqlite3_column_text(s,0));r->v=sqlite3_column_int64(s,1);if(cols==4){snprintf(r->r,sizeof(r->r),"%s",sqlite3_column_text(s,2));r->w=sqlite3_column_int64(s,3);}}if(rc!=SQLITE_DONE||sqlite3_finalize(s)!=SQLITE_OK)fail("query");sample(op,c,started);for(size_t i=0;i<len;i++){Row*r=rows+i;printf("ROW,%s,%d,%s,%lld",op,c,r->k,(long long)r->v);if(cols==4)printf(",%s,%lld",r->r,(long long)r->w);puts("");}printf("COUNT,%s,%d,%zu\n",op,c,len);free(rows);}
#define JOIN "SELECT l.k,l.v,r.k,r.v FROM l JOIN r ON l.k=r.k COLLATE NOCASE"
#define ANTI "SELECT l.k,l.v FROM l WHERE NOT EXISTS(SELECT 1 FROM r WHERE l.k=r.k COLLATE NOCASE)"
int main(int argc,char**argv){assert(argc==4);int n=atoi(argv[2]),cycles=atoi(argv[3]);assert(n>=128&&n%128==0&&cycles<=n/4);open_db(argv[1]);sql("CREATE TABLE l(occ INTEGER PRIMARY KEY AUTOINCREMENT,k TEXT NOT NULL,v INTEGER NOT NULL);CREATE TABLE r(occ INTEGER PRIMARY KEY AUTOINCREMENT,k TEXT NOT NULL,v INTEGER NOT NULL);CREATE INDEX li ON l(k COLLATE NOCASE,v,occ);CREATE INDEX ri ON r(k COLLATE NOCASE,v,occ);CREATE TABLE receipts(tx INTEGER PRIMARY KEY);CREATE TABLE effects(tx INTEGER NOT NULL,side TEXT NOT NULL,sign INTEGER NOT NULL,occ INTEGER NOT NULL,k TEXT NOT NULL,v INTEGER NOT NULL);CREATE INDEX effect_tx ON effects(tx,side,occ);CREATE TRIGGER li_log AFTER INSERT ON l BEGIN INSERT INTO effects VALUES(current_tx(),'l',1,new.occ,new.k,new.v);END;CREATE TRIGGER ld_log AFTER DELETE ON l BEGIN INSERT INTO effects VALUES(current_tx(),'l',-1,old.occ,old.k,old.v);END;CREATE TRIGGER ri_log AFTER INSERT ON r BEGIN INSERT INTO effects VALUES(current_tx(),'r',1,new.occ,new.k,new.v);END;CREATE TRIGGER rd_log AFTER DELETE ON r BEGIN INSERT INTO effects VALUES(current_tx(),'r',-1,old.occ,old.k,old.v);END;");
 tx=1;uint64_t started=ns();for(int first=0;first<n/4;first+=32){begin();for(int g=first;g<first+32;g++){insert('l',g,1,2*g);insert('l',g,0,2*g);insert('l',g,1,2*g+1);insert('l',g,0,2*g+1);if(g%4!=3){insert('r',g,1,g);insert('r',g,0,g);}}commit();}sample("seed",-1,started);sqlite3_int64 seed=tx-1;
 for(int c=0;c<cycles;c++){query("join",c,JOIN,4);query("anti",c,ANTI,2);started=ns();begin();delete_fifo('l',c,2*c);insert('l',c,1,2*c);if(c%4==3){insert('r',c,1,c);insert('r',c,0,c);}else{delete_fifo('r',c,c);delete_fifo('r',c,c);}commit();sample("mixed",c,started);}
 close_db();started=ns();open_db(argv[1]);/* force schema and WAL visibility */sql("SELECT count(*) FROM receipts");sample("reopen",-1,started);
 query("left",-1,"SELECT k,v FROM l ORDER BY occ",2);query("right",-1,"SELECT k,v FROM r ORDER BY occ",2);query("final_join",-1,JOIN,4);query("final_anti",-1,ANTI,2);
 /* Materialize historical endpoint using the same signed raw-effect ledger. */
 started=ns();char hist[1024];snprintf(hist,sizeof(hist),"CREATE TEMP TABLE hl AS SELECT occ,k,v FROM effects WHERE tx<=%lld AND side='l' GROUP BY occ HAVING sum(sign)=1;CREATE TEMP TABLE hr AS SELECT occ,k,v FROM effects WHERE tx<=%lld AND side='r' GROUP BY occ HAVING sum(sign)=1;CREATE INDEX hri ON hr(k COLLATE NOCASE,v,occ);",(long long)seed,(long long)seed);sql(hist);sample("history_admit",-1,started);
 query("history_left",-1,"SELECT k,v FROM hl ORDER BY occ",2);query("history_right",-1,"SELECT k,v FROM hr ORDER BY occ",2);query("history_join",-1,"SELECT l.k,l.v,r.k,r.v FROM hl l JOIN hr r ON l.k=r.k COLLATE NOCASE",4);query("history_anti",-1,"SELECT l.k,l.v FROM hl l WHERE NOT EXISTS(SELECT 1 FROM hr r WHERE l.k=r.k COLLATE NOCASE)",2);
 started=ns();sqlite3_stmt*s=prepare("SELECT tx FROM receipts ORDER BY tx");sqlite3_int64*rr=malloc((tx-1)*sizeof(*rr));if(!rr)exit(1);int rc;size_t i=0;while((rc=sqlite3_step(s))==SQLITE_ROW){assert(i<(size_t)(tx-1));rr[i++]=sqlite3_column_int64(s,0);}if(rc!=SQLITE_DONE||sqlite3_finalize(s)!=SQLITE_OK)fail("receipts");sample("receipts",-1,started);assert(i==(size_t)(tx-1));for(size_t j=0;j<i;j++)printf("RECEIPT,%lld\n",(long long)rr[j]);free(rr);close_db();puts("COMPLETE");return 0;}
