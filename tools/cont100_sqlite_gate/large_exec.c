#define _GNU_SOURCE
#include <errno.h>
#include <sched.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

/* Shell-independent measurement adapter. Fork test engine only after exec
 * into this small control image, so Python launcher's inherited HWM is not
 * charged to a small SQLite worker. Both remain in the watchdog's session. */
int main(int argc,char **argv){
  if(argc!=5)return 64;
  pid_t pid=fork();
  if(pid<0){perror("fork");return 71;}
  if(pid==0){
    cpu_set_t cpu;
    CPU_ZERO(&cpu);CPU_SET(0,&cpu);
    struct rlimit lim={6ULL*1024*1024*1024,6ULL*1024*1024*1024};
    if(sched_setaffinity(0,sizeof(cpu_set_t),&cpu)<0||setrlimit(RLIMIT_AS,&lim)<0){
      perror("setup");_exit(71);
    }
    execv(argv[1],argv+1);perror("execv");_exit(71);
  }
  printf("WRAPPER_PID,%ld\n",(long)pid);fflush(stdout);
  struct rusage ru;int status;
  pid_t got;
  do{got=wait4(pid,&status,0,&ru);}while(got<0&&errno==EINTR);
  if(got<0){perror("wait4");return 71;}
  printf("WRAPPER_RUSAGE,%ld,%ld.%06ld,%ld.%06ld\n",ru.ru_maxrss,
    ru.ru_utime.tv_sec,ru.ru_utime.tv_usec,ru.ru_stime.tv_sec,ru.ru_stime.tv_usec);
  fflush(stdout);
  return WIFEXITED(status)?WEXITSTATUS(status):(128+WTERMSIG(status));
}
