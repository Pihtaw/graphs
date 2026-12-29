# Сборка без cargo и внешних крейтов: rustc + METIS/KaHIP из ../ext (tools/setup_deps.sh).
EXT   ?= $(abspath ../ext)
RUSTC  = rustc --edition 2021 -C opt-level=3 -C target-cpu=native
LINK   = -L $(EXT)/local/lib -L $(EXT)/KaHIP/build -C link-args=-Wl,-rpath,$(EXT)/local/lib,-rpath,$(EXT)/KaHIP/build
BIN    = bench verify infra_graph infra_edges analyze

all: $(BIN)
bench: bench.rs tc.rs
	$(RUSTC) $(LINK) bench.rs -o $@
verify: verify.rs tc.rs
	$(RUSTC) verify.rs -o $@
infra_graph: infra_graph.rs tc.rs
	$(RUSTC) infra_graph.rs -o $@
infra_edges: infra_edges.rs
	$(RUSTC) infra_edges.rs -o $@
analyze: analyze.rs
	$(RUSTC) analyze.rs -o $@
clean:
	rm -f $(BIN)
