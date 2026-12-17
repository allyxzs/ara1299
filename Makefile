.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1299 demo
serve: build
	./bin/ara1299 serve
grafico: build
	./bin/ara1299 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	out="$${TMPDIR:-/tmp}/ara1299-grafico-check.svg"; ./bin/ara1299 grafico "$$out"; diff assets/grafico.svg "$$out"
	./bin/ara1299 demo > /dev/null
	./bin/ara1299 search exemplo/busca.json > /dev/null
clean:
	cargo clean
