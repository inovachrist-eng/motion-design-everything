# Images de travail dans $S (un dossier de ton choix).
S=${S:?donne un dossier dans S}
timeout 90 node voir-three.mjs $(cygpath -m $S) 1-weight:0.6,1.62 2-timing:0.62,1.2 3-flow:0.4,1.3 4-depth:0.9,1.4 5-claude:0.7,1.8 2>&1 | grep -v parts | cut -c1-400
cd $S; ffmpeg -v error -y -i three-1-weight-0.6.jpg -i three-1-weight-1.62.jpg -i three-2-timing-0.62.jpg -i three-2-timing-1.2.jpg -i three-3-flow-0.4.jpg -i three-3-flow-1.3.jpg -i three-4-depth-0.9.jpg -i three-4-depth-1.4.jpg -i three-5-claude-1.8.jpg -filter_complex "$(for i in 0 1 2 3 4 5 6 7 8; do printf "[$i]scale=640:360[v$i];"; done)[v0][v1][v2][v3][v4][v5][v6][v7][v8]xstack=inputs=9:layout=0_0|640_0|1280_0|0_360|640_360|1280_360|0_720|640_720|1280_720" planche-three.jpg
