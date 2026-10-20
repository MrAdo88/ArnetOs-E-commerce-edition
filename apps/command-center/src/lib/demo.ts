// Voorbeeldgegevens voor de demo-modus. Dit zijn GEEN echte cijfers; ze laten zien hoe
// het dashboard eruitziet zodra een webshop gekoppeld is (Fase 4).

export const demoKpis = {
  revenueToday: 1284.5,
  ordersToday: 37,
  adSpendToday: 212.4,
  adBudgetToday: 300,
  revenueLast7Days: [820, 1140, 960, 1310, 1205, 1490, 1284.5],
};

export interface DemoApproval {
  id: string;
  agent: string;
  title: string;
  detail: string;
  amount?: number;
}

export const demoApprovals: DemoApproval[] = [
  {
    id: "a1",
    agent: "Marketing",
    title: "Meta Ads-dagbudget verhogen",
    detail: "Campagne 'Zomeractie' presteert 34% boven doel. Voorstel: dagbudget van €50 naar €80.",
    amount: 30,
  },
  {
    id: "a2",
    agent: "Facturatie",
    title: "12 facturen versturen",
    detail: "Facturen voor bestellingen van gisteren staan klaar. Totaal €2.418,90.",
  },
  {
    id: "a3",
    agent: "Shopify",
    title: "Prijs aanpassen: 'Bamboe telefoonhoes'",
    detail: "Concurrenten verkopen gemiddeld €4 goedkoper. Voorstel: €24,95 → €21,95.",
  },
];

export type AgentPhase = 3 | 4 | 5 | 6;

export interface PlannedAgent {
  name: string;
  role: string;
  phase: AgentPhase;
}

export const plannedAgents: PlannedAgent[] = [
  { name: "CEO", role: "Verdeelt taken, stelt prioriteiten en bewaakt de prestaties van alle agents", phase: 3 },
  { name: "Shopify", role: "Producten, voorraad, bestellingen en prijzen (eerst alleen lezen)", phase: 4 },
  { name: "Executive Assistant", role: "Briefings en WhatsApp-meldingen bij budgetten, dalingen en goedkeuringen", phase: 5 },
  { name: "Marketing", role: "Advertenties, social media, e-mailcampagnes en SEO", phase: 6 },
  { name: "Video-editing", role: "Knippen, ondertitels en shorts/reels uit lange video's", phase: 6 },
  { name: "Finance", role: "Cashflow, winst per product en prognoses", phase: 6 },
  { name: "Boekhouding", role: "Transacties categoriseren en btw-overzicht NL/EU", phase: 6 },
  { name: "Facturatie", role: "Facturen maken, versturen en herinneringen", phase: 6 },
  { name: "Dropshipping", role: "Productonderzoek, leveranciers en ordertracking", phase: 6 },
  { name: "Klantenservice", role: "E-mail en chat beantwoorden", phase: 6 },
  { name: "Stream-assistent", role: "Planning, chatmoderatie en clips", phase: 6 },
];
