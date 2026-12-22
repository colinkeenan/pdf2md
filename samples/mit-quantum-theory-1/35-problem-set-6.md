[← Problem Set 5](34-problem-set-5.md) · [Contents](00-contents.md) · [Problem Set 7 →](36-problem-set-7.md)

---

# Problem Set 6

<a id="00-front-matter"></a>


## <a id="s-8-321-quantum-theory-i-fall-2017"></a>8.321 Quantum Theory-I Fall 2017

## <a id="s-prob-set-6"></a>Prob Set 6

<a id="01-1-aharanov-bohm-effect-i"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p1" href="pdf/MIT8_321F17_Pset6.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[PDF p. 1]</sup></a>

## 1. Aharanov-Bohm effect I

For a charged particle in an electromagnetic field the Lagrangian is

<a id="eq-1"></a>

```math
L = \frac{1}{2} m \dot{\vec{x}}^{2} - q\phi ( \vec{x} ) + \frac{q}{c} \vec{v} \cdot \vec{A} \qquad \text{(1)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Is the classical action $`S = dtL ( x, \dot{\vec{x}} )`$ gauge invariant? How does

```math
\int
```

it change under gauge transformation?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>How does the propagator $`K ( \vec{x} ,t ; \vec{x}^{\prime} t^{\prime} ) = \int \mathcal{D} xe^{\tfrac{iS}{\hbar}}`$ change under gauge transformation?

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>The essence of the Aharanon-Bohm effect can be illustrated by considering a particle moving on a ring of circusference $`l`$ with a non-zero flux $`\Phi`$ threading the ring. The vector potential may be taken to be tangential to the ring and has value $`A = \tfrac{\Phi}{l}`$. The propagator for this system may be found as a sum over trajectories with different windings $`m`$ around the ring. For $`0 <x<x^{\prime} <l`$,

<a id="eq-2"></a>

```math
K ( x,t ; x^{\prime} ,t^{\prime} )_{ring} = \sum_{m = -\infty}^{\infty} K ( x,t ; x^{\prime} ,t^{\prime} )_{m,ring} , \qquad \text{(2)}
```

<a id="eq-3"></a>

```math
K ( x,t ; x^{\prime} ,t^{\prime} )_{m,ring} = K ( x + ml,t ; x^{\prime} ,t^{\prime} )_{line} \qquad \text{(3)}
```

In the last equation the contribution from the paths winding $`m`$ times around the ring is expressed as that of a straight path on a line $`-\infty <x,x^{\prime} < \infty`$ representing an unwound line.

Find the propagator $`K ( x,t ; x^{\prime} ,t^{\prime} )`$ for $`x = x^{\prime}`$. Use the result for the free particle combined with the gauge transformation discussed above.

```math
1
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Discuss the behavior of the propagator as a function of applied flux $`\Phi`$. Is it periodic? What is the period?

</div>

<a id="02-2-aharanov-bohm-effect-ii"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p2" href="pdf/MIT8_321F17_Pset6.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a>

## 2. Aharanov-Bohm effect II

Consider the same system (particle in a ring threaded by magnetic flux) using a Hamiltonian approach. The Hamiltonian is

<a id="eq-4"></a>

```math
H = \frac{( p - \tfrac{q}{c} A )^{2}}{2 m} \qquad \text{(4)}
```

with $`A = \tfrac{\Phi}{l}`$ and $`p = - i \hbar_{dx}^{d}`$ is the momentum component tangential to the ring. The wave function, which is single valued, obeys the periodic boundary condition $`\psi ( x + l ) = \psi ( x )`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Find the spectrum and eigenstates.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Plot the energy of the ground state as a function of $`\Phi`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>For a particle in the ground state find the expectation value of the electric current along the ring, $`j = \tfrac{q}{m} \langle \psi | p - \tfrac{q}{c} A | \psi \rangle`$ and evaluate the magnetic moment as a function of $`\Phi`$.

</div>

3. In 1984, 25 years after the prediction of the Aharonov-Bohm (AB) effect, Aharonov and Casher [Phys. Rev. Lett. 53, 319 (1984)] predicted a “dual” effect. . In both effects, a particle is excluded from a tubular region of space, but otherwise no force acts on it. Yet it acquires a measurable quantum phase that depends on what is inside the tube of space from which it is excluded. In the AB effect, the particle is charged and the tube contains a magnetic flux. In the Aharonov-Casher (AC) effect, the particle is neutral, but has a magnetic moment, and the tube contains a line of charge. To derive their effect, Aharonov and Casher first obtained the nonrelativistic Lagrangian for a neutral particle of magnetic moment $`\mu`$ interacting with a particle of charge $`e`$. In Gaussian units

<a id="eq-5"></a>

<!-- pdf2md:fix L ( \vec{r} , \vec{v} ,R, \hbar \vec{V} ) = \frac{1}{2} m \vec{v}^{2} + \frac{1}{2} M \vec{V}^{2} + \frac{e}{c} ( \vec{v} - \vec{V} ) . \vec{A} ( \vec{r} - \vec{R} ) \qquad \text{(5)} -->

```math
L ( \vec{r} , \vec{v} , \vec{R} , \vec{V} ) = \frac{1}{2} m \vec{v}^{2} + \frac{1}{2} M \vec{V}^{2} + \frac{e}{c} ( \vec{v} - \vec{V} ) . \vec{A} ( \vec{r} - \vec{R} ) \qquad \text{(5)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The arrow over R had come out as an ħ behind it.

<a id="eq-6"></a>

```math
A ( \vec{r} - \vec{R} ) = \frac{\vec{\mu} \times ( \vec{r} - \vec{R} )}{| \vec{r} - \vec{R} |^{3}} \qquad \text{(6)}
```

where $`M,R, \hbar \vec{V}`$ and $`m, \vec{r} , \vec{v}`$ are the mass, position and velocity of the neutral and charged particle, respectively, and the vector potential

```math
2
```

<div align="right"><a href="pdf/MIT8_321F17_Pset6.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[PDF p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p3" href="pdf/MIT8_321F17_Pset6.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[PDF p. 3]</sup></a>

$`\vec{A} ( \vec{r} - \vec{R} )`$ is due to the magnetic moment. In the AB effect, the electron does not cross through a magnetic field; in the AC effect, the neutral particle does cross through an electric field. However, there is no force on either particle.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Show that L is invariant under respective interchange of $`\vec{r} , \vec{v}`$ and $`R, \hbar \vec{V}`$. Thus L is the same whether an electron interacts with a line of magnetic moments (AB effect) or a magnetic moment interacts with a line of electrons (AC effect).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Using the Lagrangian above find the phase difference between wave functions of magnetic dipoles (say, neutrons) going different ways around a line of electric charges. Show that the AC effect is geometric: the AC phase does not depend on particle velocity, it depends only on particle path.

```math
3
```

</div>


---

[← Problem Set 5](34-problem-set-5.md) · [Contents](00-contents.md) · [Problem Set 7 →](36-problem-set-7.md)
