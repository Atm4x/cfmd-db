## Diagnostic checklist — N=4096

Median ratio ≤1.5: 16/31; all paired ratios ≤1.5: 9/31. Not official gate acceptance; incomplete B00 scope.

| Операция, 4096 строк | CONT1089 | CONT1090 |
|---|---:|---:|
| [x] Γ/Bag historical admission | 0,02× | 0,03× |
| [x] Γ/Bag historical right | 0,86× | 0,93× |
| [x] Γ/Bag historical left | 0,67× | 0,93× |
| [x] Γ/Bag receipts | 1,31× | 1,22× |
| [x] Delta | 1,08× | 1,21× |
| [x] Γ/Bag final antijoin | 1,31× | 1,34× |
| [x] Γ/Bag seed | 1,13× | 1,05× |
| [x] Γ/Bag historical join | 1,08× | 1,23× |
| [x] Γ/Bag left scan | 1,39× | 1,38× |
| [x] Γ/Bag final join | 1,31× | 1,38× |
| [x] History | 1,10× | 1,03× |
| [ ] Γ/Bag right scan | 1,33× | 2,04× |
| [x] Γ/Bag historical antijoin | 1,47× | 1,30× |
| [x] Γ/Bag join | 1,37× | 1,35× |
| [x] Retry | 1,30× | 1,40× |
| [x] Γ/Bag antijoin | 1,26× | 1,36× |
| [ ] Delete | 2,05× | 1,99× |
| [ ] Γ/Bag mixed transaction | 1,49× | 1,65× |
| [ ] Insert | 1,66× | 2,03× |
| [ ] Update | 1,80× | 1,96× |
| [ ] Scalar mixed transaction | 2,08× | 2,33× |
| [ ] Redo | 2,08× | 2,40× |
| [ ] Inverse | 1,81× | 2,59× |
| [x] Ordered top with ties | 1,05× | 0,91× |
| [ ] Filter | 3,14× | 2,90× |
| [ ] Scalar seed | 5,64× | 4,98× |
| [ ] Point | 5,12× | 5,34× |
| [ ] Watch init | 7,01× | 6,28× |
| [ ] Γ/Bag reopen | 23,90× | 19,91× |
| [ ] Historical point | 14,99× | 17,81× |
| [ ] Scalar reopen | 24,51× | 28,23× |

## Diagnostic checklist — N=128

Median ratio ≤1.5: 13/31; all paired ratios ≤1.5: 11/31. Not official gate acceptance; incomplete B00 scope.

| Операция, 128 строк | CONT1089 | CONT1090 |
|---|---:|---:|
| [x] Γ/Bag historical admission | 0,13× | 0,16× |
| [x] Γ/Bag historical right | 0,90× | 0,66× |
| [x] Γ/Bag historical left | 0,90× | 0,91× |
| [x] Γ/Bag receipts | 0,46× | 0,52× |
| [x] Delta | 0,96× | 1,13× |
| [ ] Γ/Bag final antijoin | 1,39× | 1,51× |
| [x] Γ/Bag seed | 1,26× | 0,95× |
| [x] Γ/Bag historical join | 1,14× | 1,08× |
| [ ] Γ/Bag left scan | 1,23× | 1,59× |
| [x] Γ/Bag final join | 1,01× | 1,12× |
| [ ] History | 2,55× | 2,48× |
| [x] Γ/Bag right scan | 0,74× | 0,81× |
| [x] Γ/Bag historical antijoin | 1,92× | 1,44× |
| [x] Γ/Bag join | 1,09× | 1,10× |
| [ ] Retry | 1,20× | 1,53× |
| [x] Γ/Bag antijoin | 1,23× | 1,33× |
| [ ] Delete | 2,28× | 2,31× |
| [ ] Γ/Bag mixed transaction | 1,76× | 1,88× |
| [ ] Insert | 2,15× | 2,23× |
| [ ] Update | 2,23× | 2,53× |
| [ ] Scalar mixed transaction | 2,41× | 2,46× |
| [ ] Redo | 2,23× | 2,41× |
| [ ] Inverse | 2,37× | 2,38× |
| [x] Ordered top with ties | 0,48× | 0,60× |
| [ ] Filter | 1,60× | 1,94× |
| [ ] Scalar seed | 5,23× | 5,08× |
| [ ] Point | 3,42× | 4,56× |
| [ ] Watch init | 2,04× | 2,85× |
| [ ] Γ/Bag reopen | 4,45× | 4,22× |
| [ ] Historical point | 10,76× | 14,67× |
| [ ] Scalar reopen | 7,74× | 10,57× |

