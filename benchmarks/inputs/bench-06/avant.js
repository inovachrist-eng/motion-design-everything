function total(panier) {
  let t = 0;
  for (var i = 0; i < panier.length; i++) {
    t = t + panier[i].prix * panier[i].qte;
  }
  return t;
}
