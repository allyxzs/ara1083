.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1083 demo
serve: build
	./bin/ara1083 serve
grafico: build
	./bin/ara1083 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1083 grafico /tmp/ara1083-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1083-grafico-check.svg
	./bin/ara1083 demo > /dev/null
	./bin/ara1083 assess exemplo/predios.json > /dev/null
clean:
	cargo clean
