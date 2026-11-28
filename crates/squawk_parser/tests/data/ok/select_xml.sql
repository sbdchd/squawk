-- xmltable
select *
from xmltable(
    xmlnamespaces('http://example.com/books' as bk),
    '/bk:library/bk:book'
    passing xmlparse(document '<library xmlns="http://example.com/books">
               <book id="1">
                 <title>the great gatsby</title>
                 <author>f. scott fitzgerald</author>
                 <year>1925</year>
                 <price>12.99</price>
               </book>
               <book id="2">
                 <title>1984</title>
                 <author>george orwell</author>
                 <year>1949</year>
                 <price>14.99</price>
               </book>
               <book id="3">
                 <title>to kill a mockingbird</title>
                 <author>harper lee</author>
                 <year>1960</year>
                 <price>13.99</price>
               </book>
             </library>')
    columns
        row_num for ordinality,
        book_id integer path '@id',
        title text path 'bk:title',
        author text path 'bk:author',
        year integer path 'bk:year',
        price numeric(5,2) path 'bk:price' default 0.00,
        discount numeric(5,2) default 0.00 null
);

select xmlexists('/a' passing by);
select * from xmltable('/a' passing by columns a int);
select * from xmltable('/a' passing by ref by columns a int);

-- columns named no, xmlattributes and xmlnamespaces
select xmlroot(xml '<foo/>', version no, standalone yes) from (select '1.0' as no) s;
select xmlelement(name x, xmlattributes) from (select 1 as xmlattributes) t;
select * from xmltable(xmlnamespaces passing x columns a int);
select from xmltable('x' passing operator(x) columns x int);
