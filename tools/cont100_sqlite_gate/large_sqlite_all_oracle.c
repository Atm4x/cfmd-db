#define main cont1051_original_main
#include "sqlite_scalar_effect1051.c"
#undef main
int main(int argc,char **argv){
 require(argc==3);
 int64_t n=strtoll(argv[2],NULL,10);
 require(n>0&&n<=1000000);
 open_db(argv[1],0);
 sqlite3_stmt* s=prepare("SELECT id,value FROM items ORDER BY id");
 for(int64_t id=1;id<=n;++id){
  check(sqlite3_step(s),SQLITE_ROW);
  require(sqlite3_column_type(s,0)==SQLITE_INTEGER&&sqlite3_column_type(s,1)==SQLITE_INTEGER);
  require(sqlite3_column_int64(s,0)==id&&sqlite3_column_int64(s,1)==id%64);
 }
 check(sqlite3_step(s),SQLITE_DONE);check(sqlite3_finalize(s),SQLITE_OK);check(sqlite3_close(db),SQLITE_OK);
 printf("EXHAUSTIVE_EXACT_PUBLIC_SCALAR,%" PRId64 "\n",n);
}
