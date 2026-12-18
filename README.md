# 櫻花鉤吻鮭（guimeiyu）

<p align="center">
  <img src="assets/guimeiyu-logo.png" alt="櫻花鉤吻鮭 guimeiyu Logo" width="220" />
</p>

**PostgreSQL 19 Unicode / CJK 模糊字串比對、台灣主檔正規化與去重分群擴充套件（Rust / `pgrx`）**

`guimeiyu`（櫻花鉤吻鮭，Formosan landlocked salmon）針對中文與台灣企業主檔（客戶、廠商、公司名稱、中文門牌地址、統一編號、身分證與新式統一證號）設計，提供 16 個 `IMMUTABLE PARALLEL SAFE` 原生函式，讓資料清洗、模糊匹配與去重分群直接在 PostgreSQL 內一次完成。

## 功能總覽（16 個 `IMMUTABLE PARALLEL SAFE` 函式）

### 1. Unicode / CJK 編輯距離與相似度（7 個）
- `guimeiyu_levenshtein(a text, b text, max_dist int DEFAULT NULL) -> int`（支援 `max_dist` 早停剪枝，超過回傳 `-1`）
- `guimeiyu_damerau_levenshtein(a text, b text) -> int`（相鄰字元換位距離）
- `guimeiyu_levenshtein_sim(a text, b text) -> float8`
- `guimeiyu_jaro(a text, b text) -> float8`
- `guimeiyu_jaro_winkler(a text, b text, prefix_scale float8 DEFAULT 0.1) -> float8`
- `guimeiyu_ngram_jaccard(a text, b text, n int DEFAULT 2) -> float8`
- `guimeiyu_ngram_dice(a text, b text, n int DEFAULT 2) -> float8`

### 2. 台灣／CJK 主檔正規化與檢核（5 個）
- `guimeiyu_normalize_cjk(s text) -> text`（全形轉半形、ASCII 小寫、去標點、壓縮空白、`臺→台`）
- `guimeiyu_normalize_tw_company(name text) -> text`（剝除「股份有限公司 / (股)公司 / 有限公司 / 企業社」等法定後綴）
- `guimeiyu_normalize_tw_address(addr text) -> text`（中文門牌數字轉阿拉伯數字、統一 `段/巷/弄/號/樓/室/-`）
- `guimeiyu_tw_tax_id_valid(tax_id text) -> bool`（台灣 8 碼統一編號檢核，支援 2023 財政部除以 5 新規與第 7 碼為 7 特例）
- `guimeiyu_tw_national_id_valid(id text) -> bool`（台灣國民身分證與新式外來人口統一證號檢核）

### 3. 批次模糊配對與主檔去重分群（4 個）
- `guimeiyu_best_match(query text, candidates text[], min_sim float8 DEFAULT 0.0) -> text`
- `guimeiyu_best_match_score(query text, candidates text[]) -> float8`
- `guimeiyu_fuzzy_match_company(a text, b text) -> float8`
- `guimeiyu_dedup_clusters(items text[], threshold float8 DEFAULT 0.85) -> int[]`（Union-Find 連通元件分群）

## 實機驗證與單核基準測試

測試環境：**Rocky Linux 10.3 (`x86_64`) + PostgreSQL 19.0 + `pgrx 0.19.5`**，強制單核（`SET max_parallel_workers_per_gather = 0`），5 次熱身後取中位數，並逐一核對輸出與 Pure SQL 完全一致。

- **編譯狀態**：`cargo pgrx package` **0 warnings**，16 / 16 函式皆為 `IMMUTABLE PARALLEL SAFE`。
- **Python 獨立 Oracle 驗證**：**400 / 400** 通過，浮點最大絕對誤差 **`max_abs_err = 0.000e+00`**。

| 基準查詢 | 資料規模 | `guimeiyu` (ms) | Pure SQL (ms) | 單核加速比 |
|---|---:|---:|---:|---:|
| Q1 台灣統一編號批次檢核（2023 除以 5 新規） | 100,000 筆 | **10.03** | 110.97 | **11.06×** |
| Q2 台灣公司名稱正規化 | 50,000 筆 | **30.01** | 112.76 | **3.76×** |
| Q3 CJK Bigram Dice 相似度 | 20,000 組 | **35.53** | 233.54 | **6.57×** |
| Q4 台灣地址正規化（通用中文數字 vs 寫死 10 筆 `replace`） | 10,000 筆 | 13.38 | 11.59 | 0.87× |
| Q5 批次模糊最佳配對（Jaro-Winkler + Bigram Dice） | 2,000 × 10 | **18.80** | 70.86 | **3.77×** |

## 安裝方式（PostgreSQL 19）

```bash
cargo pgrx package --pg-config /usr/pgsql-19/bin/pg_config
```

```sql
CREATE EXTENSION guimeiyu;

SELECT guimeiyu_normalize_tw_address('臺北市信義區松仁路三段十二號五樓之三');
-- => 台北市信義區松仁路3段12號5樓-3

SELECT guimeiyu_tw_tax_id_valid('22099131');
-- => true
```

## 授權與貢獻者

- License: Apache-2.0
- Contributors: See [CONTRIBUTORS.md](CONTRIBUTORS.md)
