## SQLite — N4096
CONT1101: 16/31 median, 9/31 all paired ratios. CONT1102 fresh valid rows 31/31; 16/31 median and 12/31 all paired ratios among measured rows (if none, no pass rate). Missing: {}. Not official B07; no substitution of prior timings.

| Операция | CONT1101 | CONT1102 |
|---|---:|---:|
| [x] Γ/Bag historical admission | 0,04× | 0,04× |
| [x] Γ/Bag historical right | 0,88× | 0,77× |
| [x] Γ/Bag historical left | 0,78× | 0,75× |
| [x] Γ/Bag receipts | 1,47× | 1,25× |
| [x] Delta | 1,10× | 1,27× |
| [x] Γ/Bag final antijoin | 1,30× | 1,28× |
| [x] Γ/Bag seed | 1,33× | 1,11× |
| [x] Γ/Bag historical join | 1,28× | 1,24× |
| [x] Γ/Bag left scan | 1,42× | 1,26× |
| [x] Γ/Bag final join | 1,04× | 1,24× |
| [x] History | 0,99× | 0,88× |
| [x] Γ/Bag right scan | 1,28× | 1,10× |
| [x] Γ/Bag historical antijoin | 1,36× | 1,30× |
| [x] Γ/Bag join | 1,62× | 1,42× |
| [ ] Retry | 1,40× | 1,65× |
| [x] Γ/Bag antijoin | 1,49× | 1,36× |
| [ ] Delete | 2,00× | 2,69× |
| [ ] Γ/Bag mixed transaction | 1,74× | 1,88× |
| [ ] Insert | 2,04× | 2,27× |
| [ ] Update | 1,80× | 2,57× |
| [ ] Scalar mixed transaction | 2,00× | 2,66× |
| [ ] Redo | 2,12× | 2,98× |
| [ ] Inverse | 2,12× | 2,88× |
| [x] Ordered top with ties | 0,99× | 1,06× |
| [ ] Filter | 2,77× | 3,36× |
| [ ] Scalar seed | 4,40× | 5,99× |
| [ ] Point | 4,00× | 5,63× |
| [ ] Watch init | 6,05× | 10,26× |
| [ ] Γ/Bag reopen | 18,87× | 21,03× |
| [ ] Historical point | 16,11× | 16,24× |
| [ ] Scalar reopen | 30,14× | 38,25× |

Independent repeat: 31/31 valid rows, 17/31 median, 7/31 all paired ratios. Primary table remains first complete run.
