type Ligne = { prix: number; qte: number };

const total = (panier: Ligne[]): number =>
  panier.reduce((t, l) => t + l.prix * l.qte, 0);
