#define _POSIX_C_SOURCE 200809L
#include <sqlite3.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdio.h>
#include <time.h>

typedef struct SqlPair { sqlite3 *db; } SqlPair;
typedef struct SqlResult {
 uint64_t elapsed_ns;
 int64_t gamma, anti, revision;
 int64_t plus_count, minus_count, plus_sum, minus_sum;
 int status;
} SqlResult;
static int exec(sqlite3* db,const char *sql) { return sqlite3_exec(db,sql,0,0,0); }
static uint64_t nanos(void) { struct timespec ts; clock_gettime(CLOCK_MONOTONIC_RAW,&ts); return (uint64_t)ts.tv_sec*1000000000ull+(uint64_t)ts.tv_nsec; }
static int run_int(sqlite3_stmt *stmt,int64_t key) {
 sqlite3_bind_int64(stmt,1,key); int ok=sqlite3_step(stmt)==SQLITE_DONE ? 0:2; sqlite3_reset(stmt);sqlite3_clear_bindings(stmt);return ok;
}
SqlPair *sql_new(int n) {
 SqlPair *p=calloc(1,sizeof(*p)); if(!p || sqlite3_open(":memory:",&p->db)!=SQLITE_OK) abort();
 const char *ddl =
 "PRAGMA journal_mode=MEMORY; PRAGMA synchronous=OFF; PRAGMA temp_store=MEMORY;"
 "CREATE TABLE l(id INTEGER PRIMARY KEY,k INTEGER NOT NULL); CREATE INDEX lk ON l(k,id);"
 "CREATE TABLE r(id INTEGER PRIMARY KEY,k INTEGER NOT NULL); CREATE INDEX rk ON r(k,id);"
 "CREATE TABLE meta(rev INTEGER,gamma INTEGER,anti INTEGER); INSERT INTO meta VALUES(0,0,0);"
 "CREATE TABLE events(sign INTEGER,k INTEGER);"
 "CREATE TRIGGER li AFTER INSERT ON l BEGIN "
 "UPDATE meta SET gamma=gamma+(SELECT count(*) FROM r WHERE k=NEW.k), anti=anti+NOT EXISTS(SELECT 1 FROM r WHERE k=NEW.k);"
 "INSERT INTO events SELECT 1,NEW.k WHERE NOT EXISTS(SELECT 1 FROM r WHERE k=NEW.k); END;"
 "CREATE TRIGGER ld AFTER DELETE ON l BEGIN "
 "UPDATE meta SET gamma=gamma-(SELECT count(*) FROM r WHERE k=OLD.k), anti=anti-NOT EXISTS(SELECT 1 FROM r WHERE k=OLD.k);"
 "INSERT INTO events SELECT -1,OLD.k WHERE NOT EXISTS(SELECT 1 FROM r WHERE k=OLD.k); END;"
 "CREATE TRIGGER ri AFTER INSERT ON r BEGIN "
 "UPDATE meta SET gamma=gamma+(SELECT count(*) FROM l WHERE k=NEW.k),"
 "anti=anti-(SELECT count(*) FROM l WHERE k=NEW.k)*(SELECT count(*)=1 FROM r WHERE k=NEW.k);"
 "INSERT INTO events SELECT -1,k FROM l WHERE k=NEW.k AND (SELECT count(*) FROM r WHERE k=NEW.k)=1; END;"
 "CREATE TRIGGER rd AFTER DELETE ON r BEGIN "
 "UPDATE meta SET gamma=gamma-(SELECT count(*) FROM l WHERE k=OLD.k),"
 "anti=anti+(SELECT count(*) FROM l WHERE k=OLD.k)*NOT EXISTS(SELECT 1 FROM r WHERE k=OLD.k);"
 "INSERT INTO events SELECT 1,k FROM l WHERE k=OLD.k AND NOT EXISTS(SELECT 1 FROM r WHERE k=OLD.k); END;";
 if(exec(p->db,ddl)!=SQLITE_OK) { fprintf(stderr,"DDL:%s\n",sqlite3_errmsg(p->db));abort(); }
 if(exec(p->db,"BEGIN")!=SQLITE_OK) abort();
 sqlite3_stmt *insl=0,*insr=0;
 if(sqlite3_prepare_v2(p->db,"INSERT INTO l(k) VALUES(?)",-1,&insl,0)!=SQLITE_OK || sqlite3_prepare_v2(p->db,"INSERT INTO r(k) VALUES(?)",-1,&insr,0)!=SQLITE_OK) abort();
 for(int i=0;i<n;i++) {
  sqlite3_bind_int64(insl,1,i); if(sqlite3_step(insl)!=SQLITE_DONE) abort();sqlite3_reset(insl);sqlite3_clear_bindings(insl);
  sqlite3_bind_int64(insr,1,i+1);if(sqlite3_step(insr)!=SQLITE_DONE) abort();sqlite3_reset(insr);sqlite3_clear_bindings(insr);
 }
 sqlite3_finalize(insl);sqlite3_finalize(insr);
 if(exec(p->db,"DELETE FROM events; COMMIT;")!=SQLITE_OK) abort();
 return p;
}
void sql_free(SqlPair* p){if(p){sqlite3_close(p->db);free(p);}}
int sql_run(SqlPair* base,int side,int k,int clone_in_timing,SqlResult *out,int64_t *plus_keys,int64_t *minus_keys){
 *out=(SqlResult){0}; uint64_t start=0;
 if(clone_in_timing) start=nanos();
 sqlite3 *db=0; if(sqlite3_open(":memory:",&db)!=SQLITE_OK) return out->status=1;
 sqlite3_backup *b=sqlite3_backup_init(db,"main",base->db,"main");
 if(!b) return out->status=2;
 int rc=sqlite3_backup_step(b,-1);sqlite3_backup_finish(b);
 if(rc!=SQLITE_DONE) return out->status=3;
 const char *table=side==0?"l":"r";
 char dels[128],ins[80];snprintf(dels,sizeof(dels),"DELETE FROM %s WHERE id=(SELECT min(id) FROM %s WHERE k=?)",table,table);
 snprintf(ins,sizeof(ins),"INSERT INTO %s(k) VALUES(?)",table);
 sqlite3_stmt *delete_stmt=0,*insert_stmt=0;
 if(sqlite3_prepare_v2(db,dels,-1,&delete_stmt,0)!=SQLITE_OK || sqlite3_prepare_v2(db,ins,-1,&insert_stmt,0)!=SQLITE_OK) return out->status=12;
 if(!clone_in_timing)start=nanos();
 if(exec(db,"BEGIN IMMEDIATE; DELETE FROM events; UPDATE meta SET rev=rev+1 WHERE rev=0;")!=SQLITE_OK) return out->status=4;
 if(sqlite3_changes(db)!=1) return out->status=5;
 for(int i=0;i<k;i++) if(run_int(delete_stmt,i+1)) return out->status=6;
 for(int i=0;i<(k==0?1:k);i++) if(run_int(insert_stmt,40000+i)) return out->status=7;
 sqlite3_finalize(delete_stmt);sqlite3_finalize(insert_stmt);
 if(exec(db,"COMMIT")!=SQLITE_OK) return out->status=8;
 sqlite3_stmt *q=0;
 if(sqlite3_prepare_v2(db,"SELECT rev,gamma,anti FROM meta",-1,&q,0)!=SQLITE_OK)return out->status=9;
 if(sqlite3_step(q)!=SQLITE_ROW)return out->status=10;
 out->revision=sqlite3_column_int64(q,0);out->gamma=sqlite3_column_int64(q,1);out->anti=sqlite3_column_int64(q,2);sqlite3_finalize(q);
 if(sqlite3_prepare_v2(db,"SELECT sign,k FROM events ORDER BY sign,k",-1,&q,0)!=SQLITE_OK)return out->status=11;
 while(sqlite3_step(q)==SQLITE_ROW){int sign=sqlite3_column_int(q,0);int64_t key=sqlite3_column_int64(q,1);if(sign>0){if(out->plus_count>=1024)return out->status=13;plus_keys[out->plus_count++]=key;out->plus_sum+=key;}else{if(out->minus_count>=1024)return out->status=14;minus_keys[out->minus_count++]=key;out->minus_sum+=key;}}
 sqlite3_finalize(q);out->elapsed_ns=nanos()-start;
 if(exec(db,"BEGIN; UPDATE meta SET rev=rev+1 WHERE rev=0;")!=SQLITE_OK){sqlite3_close(db);return out->status=15;}
 if(sqlite3_changes(db)!=0){sqlite3_close(db);return out->status=16;}
 if(exec(db,"ROLLBACK")!=SQLITE_OK){sqlite3_close(db);return out->status=17;}
 sqlite3_close(db);return 0;
}
