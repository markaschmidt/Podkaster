pub struct CategoryQuery {
    pub major_category: &'static str,
    pub search_query: &'static str,
}

pub fn all_category_queries() -> &'static [CategoryQuery] {
    &[
        CategoryQuery {
            major_category: "Math",
            search_query: "cat:math*",
        },
        CategoryQuery {
            major_category: "Physics",
            search_query: "cat:physics* OR cat:cond-mat* OR cat:quant-ph",
        },
        CategoryQuery {
            major_category: "Biology",
            search_query: "cat:q-bio*",
        },
        CategoryQuery {
            major_category: "Chemistry",
            search_query: "cat:physics.chem-ph OR cat:cond-mat.mtrl-sci",
        },
        CategoryQuery {
            major_category: "Astronomy",
            search_query: "cat:astro-ph*",
        },
        CategoryQuery {
            major_category: "ComputerScience",
            search_query: "cat:cs*",
        },
        CategoryQuery {
            major_category: "AI",
            search_query: "cat:cs.AI OR cat:cs.LG OR cat:cs.CL OR cat:cs.CV",
        },
        CategoryQuery {
            major_category: "Statistics",
            search_query: "cat:stat*",
        },
    ]
}
