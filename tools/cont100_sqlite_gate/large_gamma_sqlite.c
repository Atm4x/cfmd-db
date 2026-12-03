#define main cont1061_original_main
#include "sqlite_gamma_bag1061.c"
#undef main
#include <inttypes.h>
static void event(const char*k,const char*p){printf("EVENT,%s,%s\n",k,p);fflush(stdout);}
static void mass(const char*name,const char*query,int64_t expected){
 event("begin",name);sqlite3_stmt*s=prepare(query);assert(sqlite3_step(s)==SQLITE_ROW);
 int64_t actual=sqlite3_column_int64(s,0);assert(actual==expected);done(s);
 printf("MASS,%s,%" PRId64 "\n",name,actual);event("end",name);
}
int main(int argc,char**argv){
 assert(argc==4);
 const char*mode=argv[1];int n=atoi(argv[3]);assert(n>0&&n<=1000000&&n%4==0);
 int groups=n/4, miss=groups/4, hit=groups-miss;struct timespec hold={0,100000000};
 uint64_t started=ns();
 if(!strcmp(mode,"seed")){
  event("begin","create");open_db(argv[2]);sql("CREATE TABLE l(occ INTEGER PRIMARY KEY AUTOINCREMENT,k TEXT NOT NULL,v INTEGER NOT NULL);CREATE TABLE r(occ INTEGER PRIMARY KEY AUTOINCREMENT,k TEXT NOT NULL,v INTEGER NOT NULL);CREATE INDEX li ON l(k COLLATE NOCASE,v,occ);CREATE INDEX ri ON r(k COLLATE NOCASE,v,occ);CREATE TABLE receipts(tx INTEGER PRIMARY KEY);CREATE TABLE effects(tx INTEGER NOT NULL,side TEXT NOT NULL,sign INTEGER NOT NULL,occ INTEGER NOT NULL,k TEXT NOT NULL,v INTEGER NOT NULL);CREATE INDEX effect_tx ON effects(tx,side,occ);CREATE TRIGGER li_log AFTER INSERT ON l BEGIN INSERT INTO effects VALUES(current_tx(),'l',1,new.occ,new.k,new.v);END;CREATE TRIGGER ld_log AFTER DELETE ON l BEGIN INSERT INTO effects VALUES(current_tx(),'l',-1,old.occ,old.k,old.v);END;CREATE TRIGGER ri_log AFTER INSERT ON r BEGIN INSERT INTO effects VALUES(current_tx(),'r',1,new.occ,new.k,new.v);END;CREATE TRIGGER rd_log AFTER DELETE ON r BEGIN INSERT INTO effects VALUES(current_tx(),'r',-1,old.occ,old.k,old.v);END;");
  event("end","create");event("begin","seed");tx=1;
  for(int first=0;first<groups;first+=32){begin();
   for(int g=first;g<first+32&&g<groups;g++){insert('l',g,1,2*g);insert('l',g,0,2*g);insert('l',g,1,2*g+1);insert('l',g,0,2*g+1);
    if(g%4!=3){insert('r',g,1,g);insert('r',g,0,g);}
   }commit();if(tx%512==0)printf("PROGRESS,%lld,%d\n",(long long)tx,first);
  }
  event("end","seed");printf("RECEIPTS,%lld\n",(long long)tx-1);
 }else{
  assert(!strcmp(mode,"reopen"));event("begin","reopen");open_db(argv[2]);
  sqlite3_stmt*s=prepare("SELECT count(*) FROM receipts");assert(sqlite3_step(s)==SQLITE_ROW);assert(sqlite3_column_int64(s,0)==(n+127)/128);done(s);event("end","reopen");
 }
 event("begin","steady");nanosleep(&hold,NULL);event("end","steady");
 mass("left","SELECT count(*) FROM l",n);mass("right","SELECT count(*) FROM r",hit*2);
 mass("join","SELECT count(*) FROM l JOIN r ON l.k=r.k COLLATE NOCASE",hit*8);
 mass("anti","SELECT count(*) FROM l WHERE NOT EXISTS(SELECT 1 FROM r WHERE l.k=r.k COLLATE NOCASE)",miss*4);
 printf("COUNT,%d\n",n);close_db();printf("COMPLETE,%d,%" PRIu64 "\n",n,ns()-started);return 0;
}
