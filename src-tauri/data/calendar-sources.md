# 内置工作日历的出处

26.12.0 于 2026-11-30 核对。SQLite 初次导入时按公历日展开已公布的年份，平年 365 行，闰年 366 行。每行保留来源版本。更新时按新公告改动数据和年度覆盖范围，用下一次数据库迁移更新现有安装中的国家日历，保留手工覆盖。

## 中国大陆 · 2020–2027

纳入国务院办公厅公布的全国放假、连休及调休上班日期。2020 年春节按补充公告延长到 2 月 2 日。跨年的元旦假期落在实际公历日上。

| 年度 | 来源 |
| --- | --- |
| 2020 | [国办发明电〔2019〕16号](https://app.www.gov.cn/govdata/gov/201911/21/451111/article.html) · [春节延长通知](https://app.www.gov.cn/govdata/gov/202001/27/453442/article.html) |
| 2021 | [国办发明电〔2020〕27号](https://app.www.gov.cn/govdata/gov/202011/26/465359/article.html) |
| 2022 | [国办发明电〔2021〕11号](https://www.beijing.gov.cn/zhengce/gwywj/202110/t20211026_2520500.html) |
| 2023 | [国办发明电〔2022〕16号](https://www.beijing.gov.cn/zhengce/zhengcefagui/202212/t20221209_2873949.html) |
| 2024 | [国办发明电〔2023〕7号](https://app.www.gov.cn/govdata/gov/202310/25/508678/article.html) · [元旦与端午节连休日期](https://www.fuzhou.gov.cn/znss/zcwj/202310/t20231025_4704736.htm) |
| 2025 | [国办发明电〔2024〕12号](https://www.gov.cn/zhengce/content/202411/content_6986382.htm) |
| 2026 | [国办发明电〔2025〕7号](https://www.gov.cn/zhengce/zhengceku/202511/content_7047091.htm) |
| 2027 | [国办发明电〔2026〕10号](https://www.gov.cn/zhengce/content/202611/content_7085101.htm) |

## 日本 · 2020–2027

取内阁府公开 CSV 中 2020 年起的记录，保留官方日文名称。数据含奥运期间移至其他日期的祝日、振替休日及两个祝日之间的休日。内阁府预计 2027 年 2 月公布 2028 年的祝日。[内阁府年度说明](https://www8.cao.go.jp/chosei/shukujitsu/gaiyou.html) · [官方 CSV](https://www8.cao.go.jp/chosei/shukujitsu/syukujitsu.csv)

## 美国 · 2020–2030

收录全国法定联邦节日当天以及 OPM 公布的周一至周五标准班制补休日。例如 2022 年元旦是周六，补休落在 2021 年 12 月 31 日。Juneteenth 自 2021 年开始。地区假期、仅限华盛顿特定地区的就职日及行政机关临时停办公告在个人设置中可按需标记。[5 U.S.C. § 6103](https://uscode.house.gov/us/usc/119-118/t5/s6103/) · [OPM 历年日历与补休日期](https://www.opm.gov/policy-data-oversight/pay-leave/federal-holidays/)
