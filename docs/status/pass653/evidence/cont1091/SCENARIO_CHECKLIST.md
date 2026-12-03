## Diagnostic checklist — N=4096

Median ratio ≤1.5: 17/31; all paired ratios ≤1.5: 13/31. Not official gate acceptance; incomplete B00 scope.

| Операция, 4096 строк | CONT1090 | CONT1091 |
|---|---:|---:|
| [x] Γ/Bag historical admission | 0,03× | 0,03× |
| [x] Γ/Bag historical right | 0,93× | 0,77× |
| [x] Γ/Bag historical left | 0,93× | 0,75× |
| [x] Γ/Bag receipts | 1,22× | 1,41× |
| [x] Delta | 1,21× | 1,12× |
| [x] Γ/Bag final antijoin | 1,34× | 1,19× |
| [x] Γ/Bag seed | 1,05× | 1,17× |
| [x] Γ/Bag historical join | 1,23× | 1,17× |
| [x] Γ/Bag left scan | 1,38× | 1,35× |
| [x] Γ/Bag final join | 1,38× | 1,15× |
| [x] History | 1,03× | 1,01× |
| [x] Γ/Bag right scan | 2,04× | 1,45× |
| [x] Γ/Bag historical antijoin | 1,30× | 1,36× |
| [x] Γ/Bag join | 1,35× | 1,38× |
| [x] Retry | 1,40× | 1,36× |
| [x] Γ/Bag antijoin | 1,36× | 1,32× |
| [ ] Delete | 1,99× | 2,80× |
| [ ] Γ/Bag mixed transaction | 1,65× | 1,74× |
| [ ] Insert | 2,03× | 2,40× |
| [ ] Update | 1,96× | 2,49× |
| [ ] Scalar mixed transaction | 2,33× | 3,03× |
| [ ] Redo | 2,40× | 2,80× |
| [ ] Inverse | 2,59× | 2,67× |
| [x] Ordered top with ties | 0,91× | 1,00× |
| [ ] Filter | 2,90× | 2,61× |
| [ ] Scalar seed | 4,98× | 5,59× |
| [ ] Point | 5,34× | 4,52× |
| [ ] Watch init | 6,28× | 6,89× |
| [ ] Γ/Bag reopen | 19,91× | 18,57× |
| [ ] Historical point | 17,81× | 19,22× |
| [ ] Scalar reopen | 28,23× | 35,55× |

## Diagnostic checklist — N=128

Median ratio ≤1.5: 13/31; all paired ratios ≤1.5: 13/31. Not official gate acceptance; incomplete B00 scope.

| Операция, 128 строк | CONT1090 | CONT1091 |
|---|---:|---:|
| [x] Γ/Bag historical admission | 0,16× | 0,14× |
| [x] Γ/Bag historical right | 0,66× | 0,95× |
| [x] Γ/Bag historical left | 0,91× | 0,77× |
| [x] Γ/Bag receipts | 0,52× | 0,45× |
| [x] Delta | 1,13× | 1,15× |
| [x] Γ/Bag final antijoin | 1,51× | 1,30× |
| [ ] Γ/Bag seed | 0,95× | 1,65× |
| [x] Γ/Bag historical join | 1,08× | 1,12× |
| [x] Γ/Bag left scan | 1,59× | 1,23× |
| [x] Γ/Bag final join | 1,12× | 1,18× |
| [ ] History | 2,48× | 2,09× |
| [x] Γ/Bag right scan | 0,81× | 0,81× |
| [ ] Γ/Bag historical antijoin | 1,44× | 1,52× |
| [x] Γ/Bag join | 1,10× | 1,05× |
| [ ] Retry | 1,53× | 1,51× |
| [x] Γ/Bag antijoin | 1,33× | 1,28× |
| [ ] Delete | 2,31× | 2,57× |
| [ ] Γ/Bag mixed transaction | 1,88× | 1,85× |
| [ ] Insert | 2,23× | 2,44× |
| [ ] Update | 2,53× | 2,58× |
| [ ] Scalar mixed transaction | 2,46× | 2,40× |
| [ ] Redo | 2,41× | 2,58× |
| [ ] Inverse | 2,38× | 2,77× |
| [x] Ordered top with ties | 0,60× | 0,62× |
| [ ] Filter | 1,94× | 1,96× |
| [ ] Scalar seed | 5,08× | 5,69× |
| [ ] Point | 4,56× | 4,10× |
| [ ] Watch init | 2,85× | 2,90× |
| [ ] Γ/Bag reopen | 4,22× | 5,03× |
| [ ] Historical point | 14,67× | 12,72× |
| [ ] Scalar reopen | 10,57× | 10,80× |

