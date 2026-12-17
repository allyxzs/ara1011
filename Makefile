.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara1011 demo

grafico: build
	./bin/ara1011 grafico assets/grafico.svg

serve: build
	./bin/ara1011 serve

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara1011 grafico /tmp/ara1011-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1011-grafico-check.svg
	./bin/ara1011 demo > /dev/null
	./bin/ara1011 guide exemplo/condicoes.json > /dev/null
	./bin/ara1011 --version

clean:
	cargo clean
