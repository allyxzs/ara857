# ARA 857 — Joalheria Design
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara857 demo

serve: build
	./bin/ara857 serve

grafico: build
	./bin/ara857 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara857 demo
	./bin/ara857 projetar exemplo/peca.json
	./bin/ara857 grafico grafico-check.svg
	diff assets/grafico.svg grafico-check.svg
	rm -f grafico-check.svg

clean:
	cargo clean
