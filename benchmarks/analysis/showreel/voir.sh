# voir.sh <plan> <secondes> : une planche du moteur.
M=../../../target/release/moteur-3d.exe; S=${S:?donne un dossier dans S}
timeout 60 $M --scene plans/$1.json --duree 2 --t $2 --vers "$(cygpath -m $S)/$1.jpg" 2>&1 | cut -c1-500
