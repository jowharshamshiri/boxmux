import"./DsnmJJEf.js";import"./8zndd0xi.js";import{f as w,s as a,a as v,b as x,d as n,r as s,n as S}from"./E9AOERj2.js";import{h as t}from"./Cc2oKZLy.js";const k={title:"Data Visualization",description:"Charts and tables in BoxMux boxes - chart types, data formats, table data in CSV or JSON, and every table_config setting."},{title:O,description:j}=k;var T=w(`<h2>Table of Contents</h2> <ul><li><a href="#charts">Charts</a></li> <li><a href="#tables">Tables</a></li> <li><a href="#data-from-scripts">Data from scripts</a></li> <li><a href="#rules-and-limits">Rules and limits</a></li></ul> <p>A box can show a chart (<code>chart_type</code>), a table (<code>table_data</code> / <code>table_config</code>) or content drawn
by a plugin (<code>plugin_component</code>, see <a href="/docs/plugin-system">Plugin System</a>). A box shows only one
of these. The chart or table is drawn as text inside the border, with a one-column margin on
the left and right, starting at the top-left corner. It uses the box’s colors, and when it is
larger than the box it scrolls (or wraps, or is cut off) according to <code>overflow_behavior</code>.</p> <h2>Charts</h2> <p>Set <code>chart_type</code> to <code>bar</code>, <code>line</code>, <code>histogram</code>, <code>pie</code> or <code>scatter</code>, and give the data in <code>chart_data</code>:</p> <pre class="language-yaml"><!></pre> <h3>Data format</h3> <p>One data point per line, as a label and a number:</p> <ul><li><code>label,value</code> (when the line contains a comma),</li> <li><code>label:value</code> (when it contains a colon and no comma),</li> <li><code>label value</code> (otherwise; the label is the first word).</li></ul> <p>Empty lines and lines starting with <code>#</code> are skipped. Any other line must be a label and a
number; otherwise the box shows an error naming the line (<code>chart data line 3 is not 'label,value': ...</code>). Points keep their order.</p> <h3>Chart types</h3> <table><thead><tr><th><code>chart_type</code></th><th>What it draws</th></tr></thead><tbody><tr><td><code>bar</code></td><td>One horizontal bar per point, with the label on the left and the value on the right. Bars are proportional to the largest value; negative values get no bar. Points beyond the height of the box are not shown.</td></tr><tr><td><code>line</code></td><td>The points in order, evenly spread from left to right, as <code>●</code> joined by a dotted line, with the largest and smallest values on the scale on the left and the labels underneath where they fit.</td></tr><tr><td><code>scatter</code></td><td>The points as <code>◆</code>. When every label is a number, a point’s label is its position from left to right; otherwise the points are evenly spread in order, like a line chart without the line.</td></tr><tr><td><code>pie</code></td><td>A filled circle whose slices (<code>█</code>, <code>▓</code>, <code>▒</code>, <code>░</code>, <code>●</code>, <code>○</code>) are proportional to the values, clockwise from the top, with a legend giving each label’s percentage. It shows the first six points; negative values get no slice, and when no value is positive the box shows <code>no positive values</code>.</td></tr><tr><td><code>histogram</code></td><td>How the values are distributed: the range from the smallest to the largest value is cut into equal parts (up to 12, and no more than there are points), and each part is a vertical bar as tall as the number of values in it. Under the bars are the counts and the start of each part. Labels are not shown.</td></tr></tbody></table> <p>The chart fills the box and is redrawn at the new size when the box or the terminal is
resized. The chart has no title of its own; the box title serves as one.</p> <pre class="language-yaml"><!></pre> <h2>Tables</h2> <p><code>table_data</code> holds the table as CSV or as a JSON array of objects. <code>table_config</code> sets how it
is drawn; it is optional.</p> <h3>CSV</h3> <p>The first line is the header row; each further line is a row. Fields are separated by commas
and trimmed of surrounding spaces. There is no quoting: a comma always separates two fields.
Empty lines are skipped.</p> <pre class="language-yaml"><!></pre> <h3>JSON</h3> <p>Data that starts with <code>[</code> is read as a JSON array of objects. The columns are the keys of the
first object, in the order they are written; keys that only later objects have are not shown,
and a key an object lacks is an empty cell. Strings,
numbers and booleans are shown as written, <code>null</code> as an empty cell, and nested arrays or objects
as JSON text. Data that is not a JSON array of objects shows an error message in the box.</p> <pre class="language-yaml"><!></pre> <h3><code>table_config</code></h3> <p>All settings are optional. Unknown keys are errors.</p> <table><thead><tr><th>Key</th><th>Type</th><th>Default</th><th>Effect</th></tr></thead><tbody><tr><td><code>show_headers</code></td><td>boolean</td><td><code>true</code></td><td>Draw the header row.</td></tr><tr><td><code>sort_column</code></td><td>string</td><td>none</td><td>Header of the column the rows are sorted by. Values that are both numbers compare as numbers; otherwise they compare as text (case-sensitive). A name that matches no header leaves the rows unsorted.</td></tr><tr><td><code>sort_ascending</code></td><td>boolean</td><td><code>true</code></td><td>Sort order for <code>sort_column</code>.</td></tr><tr><td><code>filters</code></td><td>map of column header to text</td><td>none</td><td>Show only rows whose value in each named column equals the text, ignoring case. Every filter must match, so a filter naming a column the table does not have leaves no rows.</td></tr><tr><td><code>border_style</code></td><td><code>none</code>, <code>single</code>, <code>double</code>, <code>rounded</code>, <code>thick</code></td><td><code>single</code></td><td>Lines drawn around and inside the table.</td></tr><tr><td><code>zebra_striping</code></td><td>boolean</td><td><code>false</code></td><td>Shade every other row with a gray background.</td></tr><tr><td><code>max_column_width</code></td><td>number</td><td><code>30</code></td><td>Widest a column gets, in terminal columns (wide characters count as two); longer values are cut and end with <code>…</code>. Columns are at least 3 wide.</td></tr><tr><td><code>show_row_numbers</code></td><td>boolean</td><td><code>false</code></td><td>Add a <code>#</code> column numbering the rows from 1, after filtering and sorting; on later pages the numbers continue.</td></tr><tr><td><code>page_size</code></td><td>number</td><td>none</td><td>Rows per page. Without it the table is not paged.</td></tr><tr><td><code>current_page</code></td><td>number</td><td><code>0</code></td><td>The page shown, counting from 0. Needs <code>page_size</code>.</td></tr><tr><td><code>show_page_info</code></td><td>boolean</td><td><code>false</code></td><td>Add a line <code>Page N of M (R rows)</code> under the table, counting the rows left after filtering. Needs <code>page_size</code>.</td></tr></tbody></table> <p>Filtering happens first, then sorting, then paging. Rows with fewer fields than the header
get empty cells; extra fields are dropped. Data with no header line shows <code>No data</code>; a header
with no rows draws just the header.</p> <pre class="language-yaml"><!></pre> <p>Paging and sorting are set in the configuration; there are no keys or clicks that change them
while BoxMux runs. To show another page from a script, replace the box through the control
socket (<code>boxmux replace_box</code>) with a different <code>current_page</code>.</p> <h2>Data from scripts</h2> <p>Without <code>chart_data</code> (or <code>table_data</code>), a chart or table uses the output of the box’s script:
the text of the box’s visible tab, with ANSI color codes removed. With a <code>refresh_interval</code>,
the chart or table is redrawn from each new output.</p> <pre class="language-yaml"><!></pre> <p>With <code>append_output: true</code>, each run’s output is added to the previous output, so a line chart
can grow over time. Nothing is ever removed from it, so use this for bounded sessions.</p> <pre class="language-yaml"><!></pre> <p>The scripts above use <code>bash</code>, the default shell on Unix. On Windows scripts run in PowerShell
unless <code>app.shell</code> says otherwise.</p> <h2>Rules and limits</h2> <p>These are checked when the configuration is loaded:</p> <ul><li><code>chart_data</code> needs a <code>chart_type</code>.</li> <li>A chart needs <code>chart_data</code> or a <code>script</code>.</li> <li>A box with <code>table_config</code> needs <code>table_data</code> or a <code>script</code>.</li> <li>A box has at most one of <code>plugin_component</code>, <code>chart_type</code> and <code>table_data</code>/<code>table_config</code>.</li></ul> <p>While drawing:</p> <ul><li>A chart needs an area of at least 20 columns by 5 rows. The area is the inside of the
border less a one-column margin on each side, so the box must be at least 24 columns wide
and 7 rows tall; a smaller box shows <code>too small</code>.</li> <li>A chart without data points shows <code>no chart data</code>.</li></ul>`,1);function D(d){var r=T(),e=a(v(r),10),h=n(e);t(h,()=>`<code class="language-yaml"><span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> main
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> resources
          <span class="token key atrule">title</span><span class="token punctuation">:</span> Resource usage
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">chart_type</span><span class="token punctuation">:</span> bar
          <span class="token key atrule">chart_data</span><span class="token punctuation">:</span> <span class="token punctuation">|</span><span class="token scalar string">
            CPU,67
            Memory,45
            Disk,89
            Network,23</span></code>`),s(e);var o=a(e,16),y=n(o);t(y,()=>`<code class="language-yaml"><span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> charts
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">title</span><span class="token punctuation">:</span> Chart types
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> trend
          <span class="token key atrule">title</span><span class="token punctuation">:</span> Requests per hour (line)
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">chart_type</span><span class="token punctuation">:</span> line
          <span class="token key atrule">chart_data</span><span class="token punctuation">:</span> <span class="token punctuation">|</span><span class="token scalar string">
            00h,120
            04h,80
            08h,340
            12h,510
            16h,470
            20h,260</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> share
          <span class="token key atrule">title</span><span class="token punctuation">:</span> Disk share (pie)
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">chart_type</span><span class="token punctuation">:</span> pie
          <span class="token key atrule">chart_data</span><span class="token punctuation">:</span> <span class="token punctuation">|</span><span class="token scalar string">
            System,30
            Home,55
            Free,15</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> latency
          <span class="token key atrule">title</span><span class="token punctuation">:</span> Latency samples (scatter)
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">chart_type</span><span class="token punctuation">:</span> scatter
          <span class="token key atrule">chart_data</span><span class="token punctuation">:</span> <span class="token punctuation">|</span><span class="token scalar string">
            a,12
            b,30
            c,18
            d,25</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> sizes
          <span class="token key atrule">title</span><span class="token punctuation">:</span> Sizes (histogram)
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">chart_type</span><span class="token punctuation">:</span> histogram
          <span class="token key atrule">chart_data</span><span class="token punctuation">:</span> <span class="token punctuation">|</span><span class="token scalar string">
            v1,5
            v2,12
            v3,8
            v4,15</span></code>`),s(o);var p=a(o,10),m=n(p);t(m,()=>`<code class="language-yaml"><span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> main
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> staff
          <span class="token key atrule">title</span><span class="token punctuation">:</span> Staff
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">table_data</span><span class="token punctuation">:</span> <span class="token punctuation">|</span><span class="token scalar string">
            Name,Department,Salary
            Alice,Engineering,75000
            Bob,Marketing,65000
            Carol,Engineering,78000
            David,Sales,72000</span>
          <span class="token key atrule">table_config</span><span class="token punctuation">:</span>
            <span class="token key atrule">sort_column</span><span class="token punctuation">:</span> Salary
            <span class="token key atrule">sort_ascending</span><span class="token punctuation">:</span> <span class="token boolean important">false</span>
            <span class="token key atrule">border_style</span><span class="token punctuation">:</span> double</code>`),s(p);var c=a(p,6),b=n(c);t(b,()=>`<code class="language-yaml"><span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> main
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> products
          <span class="token key atrule">title</span><span class="token punctuation">:</span> Electronics
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">table_data</span><span class="token punctuation">:</span> <span class="token punctuation">|</span><span class="token scalar string">
            [
              &#123;"product": "Laptop", "price": 1299, "category": "Electronics"&#125;,
              &#123;"product": "Chair", "price": 299, "category": "Furniture"&#125;,
              &#123;"product": "Keyboard", "price": 149, "category": "Electronics"&#125;,
              &#123;"product": "Mouse", "price": 79, "category": "Electronics"&#125;
            ]</span>
          <span class="token key atrule">table_config</span><span class="token punctuation">:</span>
            <span class="token key atrule">sort_column</span><span class="token punctuation">:</span> price
            <span class="token key atrule">filters</span><span class="token punctuation">:</span>
              <span class="token key atrule">category</span><span class="token punctuation">:</span> electronics
            <span class="token key atrule">show_row_numbers</span><span class="token punctuation">:</span> <span class="token boolean important">true</span></code>`),s(c);var l=a(c,10),g=n(l);t(g,()=>`<code class="language-yaml"><span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> main
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> inventory
          <span class="token key atrule">title</span><span class="token punctuation">:</span> Inventory<span class="token punctuation">,</span> page 1
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">table_data</span><span class="token punctuation">:</span> <span class="token punctuation">|</span><span class="token scalar string">
            ID,Item,Price
            1,Widget A,12.99
            2,Widget B,24.99
            3,Gadget X,45.00
            4,Tool Y,78.50
            5,Device Z,199.99
            6,Component 1,8.75
            7,Component 2,15.25</span>
          <span class="token key atrule">table_config</span><span class="token punctuation">:</span>
            <span class="token key atrule">sort_column</span><span class="token punctuation">:</span> Price
            <span class="token key atrule">sort_ascending</span><span class="token punctuation">:</span> <span class="token boolean important">false</span>
            <span class="token key atrule">border_style</span><span class="token punctuation">:</span> rounded
            <span class="token key atrule">max_column_width</span><span class="token punctuation">:</span> <span class="token number">12</span>
            <span class="token key atrule">page_size</span><span class="token punctuation">:</span> <span class="token number">3</span>
            <span class="token key atrule">current_page</span><span class="token punctuation">:</span> <span class="token number">0</span>
            <span class="token key atrule">show_page_info</span><span class="token punctuation">:</span> <span class="token boolean important">true</span></code>`),s(l);var u=a(l,8),f=n(u);t(f,()=>`<code class="language-yaml"><span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> main
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">title</span><span class="token punctuation">:</span> Live data
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> disk
          <span class="token key atrule">title</span><span class="token punctuation">:</span> Disk use (%)
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">chart_type</span><span class="token punctuation">:</span> bar
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">5000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> df <span class="token punctuation">-</span>P <span class="token punctuation">|</span> awk 'NR <span class="token punctuation">></span> 1 <span class="token punctuation">&#123;</span> sub("%"<span class="token punctuation">,</span> <span class="token string">""</span><span class="token punctuation">,</span> $5); print $6 "<span class="token punctuation">,</span>" $5 <span class="token punctuation">&#125;</span>'

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> files
          <span class="token key atrule">title</span><span class="token punctuation">:</span> Largest files here
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">10000</span>
          <span class="token key atrule">table_config</span><span class="token punctuation">:</span>
            <span class="token key atrule">sort_column</span><span class="token punctuation">:</span> Bytes
            <span class="token key atrule">sort_ascending</span><span class="token punctuation">:</span> <span class="token boolean important">false</span>
            <span class="token key atrule">page_size</span><span class="token punctuation">:</span> <span class="token number">10</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> echo "Name<span class="token punctuation">,</span>Bytes"
            <span class="token punctuation">-</span> ls <span class="token punctuation">-</span>l <span class="token punctuation">|</span> awk 'NR <span class="token punctuation">></span> 1 <span class="token punctuation">&#123;</span> print $9 "<span class="token punctuation">,</span>" $5 <span class="token punctuation">&#125;</span>'</code>`),s(u);var i=a(u,4),_=n(i);t(_,()=>`<code class="language-yaml"><span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> main
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> samples
          <span class="token key atrule">title</span><span class="token punctuation">:</span> Random samples
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">chart_type</span><span class="token punctuation">:</span> line
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">2000</span>
          <span class="token key atrule">append_output</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> echo "$(date +%S)<span class="token punctuation">,</span>$((RANDOM % 100))"</code>`),s(i),S(12),x(d,r)}const P=Object.freeze(Object.defineProperty({__proto__:null,default:D,metadata:k},Symbol.toStringTag,{value:"Module"}));export{P as _};
