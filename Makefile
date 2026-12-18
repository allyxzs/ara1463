.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1463 demo
serve: build
	./bin/ara1463 serve
grafico: build
	./bin/ara1463 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1463 grafico /tmp/ara1463-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1463-grafico-check.svg
	./bin/ara1463 demo > /dev/null
	./bin/ara1463 solve exemplo/satelites.json > /dev/null
clean:
	cargo clean
