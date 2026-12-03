#define _POSIX_C_SOURCE 200809L
#include <sqlite3.h>
#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

static sqlite3 *db;
static void check(int rc, int expected) {
    if (rc != expected) { fprintf(stderr, "SQLite rc=%d expected=%d: %s\n", rc, expected, db ? sqlite3_errmsg(db) : "open failed"); exit(1); }
}
static void sql(const char *query) { check(sqlite3_exec(db, query, NULL, NULL, NULL), SQLITE_OK); }
static sqlite3_stmt *prepare(const char *query) {
    sqlite3_stmt *s = NULL; check(sqlite3_prepare_v2(db, query, -1, &s, NULL), SQLITE_OK); return s;
}
static void bind(sqlite3_stmt *s, int i, int64_t value) { check(sqlite3_bind_int64(s, i, value), SQLITE_OK); }
static void done(sqlite3_stmt *s) { check(sqlite3_step(s), SQLITE_DONE); check(sqlite3_finalize(s), SQLITE_OK); }
static void mutation(const char *query, int64_t a, int64_t b, int two) {
    sqlite3_stmt *s = prepare(query); bind(s, 1, a); if (two) bind(s, 2, b); done(s);
    if (sqlite3_changes(db) != 1) exit(2);
}
static int64_t point(int64_t id) {
    sqlite3_stmt *s = prepare("SELECT value FROM items WHERE id=?"); bind(s, 1, id);
    check(sqlite3_step(s), SQLITE_ROW); int64_t value = sqlite3_column_int64(s, 0); done(s); return value;
}
static uint64_t now(void) { struct timespec t; if (clock_gettime(CLOCK_MONOTONIC, &t)) exit(2); return (uint64_t)t.tv_sec*1000000000+t.tv_nsec; }
static void sample(const char *op, int64_t cycle, uint64_t start) { printf("SAMPLE,%s,%" PRId64 ",%" PRIu64 "\n", op, cycle, now()-start); }
static void begin(void) { sql("BEGIN IMMEDIATE"); }
static void commit(int64_t tx) { mutation("INSERT INTO receipts VALUES(?,?)", tx, tx, 1); sql("COMMIT"); }
static void open_db(const char *path, int create) {
    check(sqlite3_open_v2(path, &db, SQLITE_OPEN_READWRITE | (create ? SQLITE_OPEN_CREATE : 0), NULL), SQLITE_OK);
    sql("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA wal_autocheckpoint=0");
}
static void dump(const char *prefix, const char *query) {
    sqlite3_stmt *s = prepare(query); int rc;
    while ((rc = sqlite3_step(s)) == SQLITE_ROW) printf("%s,%" PRId64 ",%" PRId64 "\n", prefix, (int64_t)sqlite3_column_int64(s, 0), (int64_t)sqlite3_column_int64(s, 1));
    check(rc, SQLITE_DONE); check(sqlite3_finalize(s), SQLITE_OK);
}
int main(int argc, char **argv) {
    if (argc != 4) return 2;
    int64_t n = atoll(argv[2]), cycles = atoll(argv[3]), tx = 1;
    if (n <= 0 || cycles <= 0 || n > 1000000000 || cycles > 1000000000) return 2;
    fprintf(stderr, "SQLite %s; WAL synchronous FULL; autocheckpoint disabled\n", sqlite3_libversion());
    for (int i=0; sqlite3_compileoption_get(i); ++i) fprintf(stderr, "%s\n", sqlite3_compileoption_get(i));
    open_db(argv[1], 1); sql("CREATE TABLE items(id INTEGER PRIMARY KEY, value INTEGER NOT NULL); CREATE TABLE receipts(tx INTEGER PRIMARY KEY, revision INTEGER NOT NULL)");
    for (int64_t first=1; first<=n; first+=128) {
        begin(); for(int64_t id=first; id<=n && id<first+128; ++id) mutation("INSERT INTO items VALUES(?,?)", id, 2*id, 1); commit(tx++);
    }
    for (int64_t c=0; c<cycles; ++c) {
        int64_t key=c%n+1, temp=n+c+1; uint64_t start=now();
        int64_t value=point(key); sample("point", c, start); printf("POINT,%" PRId64 ",%" PRId64 ",%" PRId64 "\n", c,key,value);
        start=now(); begin(); mutation("INSERT INTO items VALUES(?,?)",temp,-temp,1); commit(tx++); sample("insert",c,start);
        start=now(); begin(); mutation("UPDATE items SET value=? WHERE id=?",1000000000+c,key,1); commit(tx++); sample("update",c,start);
        start=now(); begin(); mutation("DELETE FROM items WHERE id=?",temp,0,0); commit(tx++); sample("delete",c,start);
    }
    check(sqlite3_close(db),SQLITE_OK); db=NULL; uint64_t start=now(); open_db(argv[1],0); sample("reopen",0,start);
    dump("STATE","SELECT id,value FROM items ORDER BY id"); dump("RECEIPT","SELECT tx,revision FROM receipts ORDER BY tx");
    check(sqlite3_close(db),SQLITE_OK); return 0;
}
