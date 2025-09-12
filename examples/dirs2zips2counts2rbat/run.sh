#!/bin/sh

gen(){
	dname=$1

	mkdir -p "${dname}"

	echo h00 > "${dname}/t00.txt"
	echo h01 > "${dname}/t01.txt"

	echo h10 > "${dname}/t10.txt"
	echo h11 > "${dname}/t11.txt"

	echo h20 > "${dname}/t20.txt"
	echo h21 > "${dname}/t21.txt"

	ls "${dname}"/t0?.txt | zip -@ -o -v "${dname}/z0.zip"
	ls "${dname}"/t1?.txt | zip -@ -o -v "${dname}/z1.zip"
	ls "${dname}"/t2?.txt | zip -@ -o -v "${dname}/z2.zip"
}

geninput(){
	echo generating input dirs...

	gen ./sample.d/cafef00d-0000-beaf-face-864299792458/2025/09/07
	gen ./sample.d/cafef00d-0000-beaf-face-864299792458/2025/09/08
	gen ./sample.d/cafef00d-0000-beaf-face-864299792458/2025/09/09

	gen ./sample.d/cafef00d-0001-beaf-face-864299792458/2025/09/07
	gen ./sample.d/cafef00d-0001-beaf-face-864299792458/2025/09/08
	gen ./sample.d/cafef00d-0001-beaf-face-864299792458/2025/09/09

	gen ./sample.d/cafef00d-0002-beaf-face-864299792458/2025/09/07
	gen ./sample.d/cafef00d-0002-beaf-face-864299792458/2025/09/08
	gen ./sample.d/cafef00d-0002-beaf-face-864299792458/2025/09/09
}

zcnt=$( find ./sample.d -type f -name '*.zip' | wc -l )
test ${zcnt} -eq 27 || geninput

cd ./sample.d

find \
	. \
	-mindepth 4 \
	-maxdepth 4 \
	-type d |
	sed \
		-n \
		-e s/..// \
		-e 's,^,/guest.d/,' \
		-e p |
	sort |
	wazero \
		run \
		-mount "${PWD}:/guest.d:ro" \
		../dirs2zips2counts2rbat.wasm
