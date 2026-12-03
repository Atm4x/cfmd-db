## SQLite — N=4096

Last full measured CONT1097: 16/31 median, 12/31 all pairs. CONT1100 NOT RUN. Fresh valid rows 31/31; 16/31 median and 9/31 all paired ratios meet target among measured rows (if zero rows, no pass rate). Not official B07. Missing campaign: {}.

| Операция, 4096 строк | CONT1097 | CONT1100 | CONT1101 |
|---|---:|---:|---:|
| [x] Γ/Bag historical admission | 0,02× | NOT RUN | 0,04× |
| [x] Γ/Bag historical right | 0,90× | NOT RUN | 0,88× |
| [x] Γ/Bag historical left | 0,79× | NOT RUN | 0,78× |
| [x] Γ/Bag receipts | 2,97× | NOT RUN | 1,47× |
| [x] Delta | 1,09× | NOT RUN | 1,10× |
| [x] Γ/Bag final antijoin | 1,38× | NOT RUN | 1,30× |
| [x] Γ/Bag seed | 1,14× | NOT RUN | 1,33× |
| [x] Γ/Bag historical join | 1,23× | NOT RUN | 1,28× |
| [x] Γ/Bag left scan | 1,30× | NOT RUN | 1,42× |
| [x] Γ/Bag final join | 1,21× | NOT RUN | 1,04× |
| [x] History | 1,02× | NOT RUN | 0,99× |
| [x] Γ/Bag right scan | 1,17× | NOT RUN | 1,28× |
| [x] Γ/Bag historical antijoin | 1,38× | NOT RUN | 1,36× |
| [ ] Γ/Bag join | 1,39× | NOT RUN | 1,62× |
| [x] Retry | 1,31× | NOT RUN | 1,40× |
| [x] Γ/Bag antijoin | 1,35× | NOT RUN | 1,49× |
| [ ] Delete | 2,32× | NOT RUN | 2,00× |
| [ ] Γ/Bag mixed transaction | 1,60× | NOT RUN | 1,74× |
| [ ] Insert | 2,08× | NOT RUN | 2,04× |
| [ ] Update | 2,13× | NOT RUN | 1,80× |
| [ ] Scalar mixed transaction | 2,14× | NOT RUN | 2,00× |
| [ ] Redo | 2,09× | NOT RUN | 2,12× |
| [ ] Inverse | 2,38× | NOT RUN | 2,12× |
| [x] Ordered top with ties | 0,95× | NOT RUN | 0,99× |
| [ ] Filter | 2,36× | NOT RUN | 2,77× |
| [ ] Scalar seed | 5,34× | NOT RUN | 4,40× |
| [ ] Point | 4,58× | NOT RUN | 4,00× |
| [ ] Watch init | 5,74× | NOT RUN | 6,05× |
| [ ] Γ/Bag reopen | 19,18× | NOT RUN | 18,87× |
| [ ] Historical point | 15,52× | NOT RUN | 16,11× |
| [ ] Scalar reopen | 29,83× | NOT RUN | 30,14× |
