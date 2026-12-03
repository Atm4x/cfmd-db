import sqlite3, sys, time, os, statistics
path=sys.argv[1]
mode=sys.argv[2]
n=int(sys.argv[3]) if len(sys.argv)>3 else 100000
batch=int(sys.argv[4]) if len(sys.argv)>4 else 5000
ns=time.perf_counter_ns
if mode=='create':
    try: os.remove(path)
    except FileNotFoundError: pass
    for ext in ('-wal','-shm'):
        try: os.remove(path+ext)
        except FileNotFoundError: pass
    db=sqlite3.connect(path)
    db.execute('PRAGMA journal_mode=WAL');db.execute('PRAGMA synchronous=FULL')
    db.executescript('CREATE TABLE users(id INTEGER,grp INTEGER); CREATE TABLE orders(uid INTEGER,val INTEGER); CREATE INDEX idx_users ON users(id); CREATE INDEX idx_orders ON orders(uid);')
    t=ns()
    for k in range(0,n,batch):
        db.executemany('INSERT INTO users VALUES(?,?)', ((j+1,(j+1)%100) for j in range(k,min(n,k+batch))))
        db.executemany('INSERT INTO orders VALUES(?,?)', ((j+1,(j+1)%13) for j in range(k,min(n,k+batch))))
        db.commit()
    print('SQLITE_INSERT ms=',round((ns()-t)/1e6,3))
    print('SQLITE_FILE_BYTES=',os.path.getsize(path))
    db.close()
elif mode=='read':
    t=ns();db=sqlite3.connect(path);q=ns();
    row=db.execute('SELECT COUNT(*) FROM users WHERE id=?',(n//2+1,)).fetchone()[0]
    r=ns();db.close();print('SQLITE_CONNECT ms=',round((q-t)/1e6,4),'SQLITE_FIRST_POINT ms=',round((r-q)/1e6,4),'count=',row)
elif mode=='mutate':
    db=sqlite3.connect(path); db.execute('PRAGMA synchronous=FULL')
    for typ in ('insert','update','delete'):
        val=n+10 if typ=='insert' else n//2
        t=ns()
        if typ=='insert': db.execute('INSERT INTO users VALUES (?,?)',(val,11))
        if typ=='update': db.execute('UPDATE users SET grp=? WHERE id=?',(77,val))
        if typ=='delete': db.execute('DELETE FROM users WHERE id=?',(val,))
        db.commit()
        print('SQLITE_'+typ.upper()+'_COMMIT ms=',round((ns()-t)/1e6,4))
    db.close()
