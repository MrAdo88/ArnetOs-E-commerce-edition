# XAF 3.2-schema (alleen voor de tests)

`XmlAuditfileFinancieel3.2.xsd` is het openbare XML-schema van de **Auditfile Financieel versie 3.2**
(XML Platform / Belastingdienst, namespace `http://www.auditfiles.nl/XAF/3.2`). ARNET gebruikt het
alleen in `cargo test` om te controleren dat de auditfile die ARNET maakt geldig is
(`src/auditfile.rs`, test `valid_against_the_official_xsd`, met `xmllint`).

Herkomst van dit exemplaar: meegeleverd in de open-source Odoo-module
`l10n_nl_xaf_auditfile_export` (OCA, versie 18.0.2.0.0, map `data/`), ongewijzigd.
