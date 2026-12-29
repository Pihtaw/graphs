# TwinCap: эксперимент на графах интернет-инфраструктуры (производственная практика)

Код к отчёту по производственной практике, Молькова А. Е., ИТМО.
Все программы написаны на Rust в олимпиадном стиле: один файл на программу, только стандартная
библиотека, без cargo и внешних крейтов. Общий код (граф, сжатие, метрики) лежит в `src/tc.rs` и
подключается строкой `mod tc;`. METIS и KaHIP вызываются напрямую через `extern "C"`.

## Структура

```
src/
  tc.rs           общий модуль: граф (CSR), чтение и запись формата METIS, сжатие TwinCap, проекция, метрики
  bench.rs        сравнение «без сжатия / со сжатием» для METIS и KaHIP, вывод CSV
  verify.rs       проверка реализации полным перебором на малых графах
  infra_edges.rs  открытые данные -> типизированные списки рёбер (в нём же маленький разборщик JSON)
  infra_graph.rs  списки рёбер -> граф (наибольшая компонента) и сводка сжатия по типам объектов
  analyze.rs      сводные таблицы для отчёта из results/infra_main.csv
  Makefile        сборка через rustc
tools/
  setup_deps.sh   сборка METIS 5.2 и KaHIP 3 в ./ext
  fetch_infra.sh  загрузка открытых данных и построение графов
  run_infra.sh    сам эксперимент
  firehol_feeds.txt  список использованных фидов FireHOL
results/
  verify.txt            результат verify 3000
  infra_redundancy.txt  сжатие графов без порционирования, доли склеенных объектов по типам
  infra_main.csv        все запуски bench (по строке на запуск)
  summary.txt           вывод analyze — из него взяты числа в отчёте
```

## Запуск (Linux)

Нужны `rustc` (1.70 или новее), `git`, `cmake`, `make`, `g++`, `curl`, `xz`.

```bash
./tools/setup_deps.sh                        # METIS, KaHIP -> ./ext (несколько минут)
cd src && make && cd ..                      # сборка всех программ
./src/verify 3000 > results/verify.txt       # проверка реализации (около 20 с)
./tools/fetch_infra.sh                       # данные -> data/, графы -> data/graphs_infra
./tools/run_infra.sh                         # эксперимент (около 10 минут на 2 ядрах)
./src/analyze results/infra_main.csv > results/summary.txt
```

Числа в отчёте получены на снимке данных от 29.12.2026. Свежие данные дадут немного другие
графы; время зависит от машины, разрез — от seed.

## Формат строки results/infra_main.csv

`graph,k,partitioner,seed,n,m,n_red,m_red,t_reduce,base_t,base_cut,base_imb,red_t,red_t_proj,red_cut,red_imb,check`

`base_*` — разбиватель на исходном графе, `red_*` — на сжатом графе с проекцией обратно.
`check = 1` — разрез и веса частей после проекции совпали с вычисленными на сжатом графе.
Разбиватели: `metis`, `kesoc` (KaHIP-ECOSOCIAL), `keco` (KaHIP-ECO).
