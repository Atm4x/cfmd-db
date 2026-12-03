## Diagnostic checklist — N=4096

Median ratio ≤1.5: 15/31; all paired ratios ≤1.5: 13/31. Not official gate acceptance; incomplete B00 scope.

| Операция, 4096 строк | CONT1092 | CONT1093 |
|---|---:|---:|
| [x] Γ/Bag historical admission | 0,03× | 0,02× |
| [x] Γ/Bag historical right | 0,87× | 0,89× |
| [x] Γ/Bag historical left | 0,59× | 0,73× |
| [x] Γ/Bag receipts | 0,94× | 1,10× |
| [x] Delta | 1,12× | 1,29× |
| [x] Γ/Bag final antijoin | 1,37× | 1,35× |
| [x] Γ/Bag seed | 1,07× | 1,12× |
| [x] Γ/Bag historical join | 1,18× | 1,28× |
| [x] Γ/Bag left scan | 1,27× | 1,36× |
| [x] Γ/Bag final join | 1,25× | 1,21× |
| [x] History | 0,99× | 0,94× |
| [ ] Γ/Bag right scan | 1,43× | 1,63× |
| [x] Γ/Bag historical antijoin | 1,37× | 1,41× |
| [x] Γ/Bag join | 1,45× | 1,38× |
| [ ] Retry | 1,30× | 1,64× |
| [x] Γ/Bag antijoin | 1,41× | 1,39× |
| [ ] Delete | 2,46× | 2,56× |
| [ ] Γ/Bag mixed transaction | 1,79× | 2,19× |
| [ ] Insert | 2,18× | 2,23× |
| [ ] Update | 2,00× | 2,39× |
| [ ] Scalar mixed transaction | 2,51× | 2,77× |
| [ ] Redo | 2,63× | 2,71× |
| [ ] Inverse | 2,48× | 2,73× |
| [x] Ordered top with ties | 0,93× | 0,92× |
| [ ] Filter | 2,95× | 2,89× |
| [ ] Scalar seed | 5,53× | 5,68× |
| [ ] Point | 5,28× | 5,69× |
| [ ] Watch init | 6,51× | 6,84× |
| [ ] Γ/Bag reopen | 18,46× | 20,59× |
| [ ] Historical point | 15,82× | 17,73× |
| [ ] Scalar reopen | 30,86× | 34,72× |

## Diagnostic checklist — N=128

Median ratio ≤1.5: 14/31; all paired ratios ≤1.5: 12/31. Not official gate acceptance; incomplete B00 scope.

| Операция, 128 строк | CONT1092 | CONT1093 |
|---|---:|---:|
| [x] Γ/Bag historical admission | 0,16× | 0,15× |
| [x] Γ/Bag historical right | 0,92× | 0,95× |
| [x] Γ/Bag historical left | 0,87× | 0,87× |
| [x] Γ/Bag receipts | 0,51× | 0,50× |
| [x] Delta | 0,98× | 1,00× |
| [x] Γ/Bag final antijoin | 1,28× | 1,45× |
| [x] Γ/Bag seed | 1,24× | 1,01× |
| [ ] Γ/Bag historical join | 1,04× | 1,80× |
| [x] Γ/Bag left scan | 1,16× | 1,19× |
| [x] Γ/Bag final join | 1,36× | 1,19× |
| [ ] History | 1,93× | 2,40× |
| [x] Γ/Bag right scan | 0,76× | 0,76× |
| [ ] Γ/Bag historical antijoin | 1,54× | 1,63× |
| [x] Γ/Bag join | 1,27× | 1,17× |
| [x] Retry | 1,17× | 1,19× |
| [x] Γ/Bag antijoin | 1,34× | 1,31× |
| [ ] Delete | 2,22× | 1,86× |
| [ ] Γ/Bag mixed transaction | 1,78× | 1,82× |
| [ ] Insert | 2,35× | 2,52× |
| [ ] Update | 2,19× | 1,68× |
| [ ] Scalar mixed transaction | 2,52× | 2,10× |
| [ ] Redo | 2,62× | 2,17× |
| [ ] Inverse | 2,21× | 2,14× |
| [x] Ordered top with ties | 0,58× | 0,51× |
| [ ] Filter | 1,74× | 1,67× |
| [ ] Scalar seed | 5,86× | 6,44× |
| [ ] Point | 3,65× | 3,49× |
| [ ] Watch init | 2,73× | 2,93× |
| [ ] Γ/Bag reopen | 5,62× | 2,92× |
| [ ] Historical point | 11,79× | 11,29× |
| [ ] Scalar reopen | 9,02× | 5,03× |

