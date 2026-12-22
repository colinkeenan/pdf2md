[← Lecture 14 Notes](15-lecture-14-notes.md) · [Contents](00-contents.md) · [Lecture 18 Notes →](17-lecture-18-notes.md)

---

# Lecture 15 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p74" href="pdf/MIT8_321F17_lec15.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 74]</sup></a> <sup>Lecture 15 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-15-nov-1-2017"></a>Lecture 15 (Nov. 1, 2017)

<a id="01-15-1-charged-particle-in-a-uniform-magnetic-field"></a>

## 15.1 Charged Particle in a Uniform Magnetic Field

Last time, we discussed the quantum mechanics of a charged particle moving in a uniform magnetic field $`\boldsymbol{B} = B \hat{\boldsymbol{z}}`$. We decomposed the Hamiltonian as

<a id="eq-15.1"></a>

```math
H = \frac{p_{z}^{2}}{2 m} + H_{2 d} , \qquad \text{(15.1)}
```

with

<a id="eq-15.2"></a>

```math
H_{2 d} = \frac{\Pi_{x}^{2} + \Pi_{y}^{2}}{2 m.} \qquad \text{(15.2)}
```

The Hamiltonian $`H_{2 d}`$ has spectrum

<a id="eq-15.3"></a>

```math
E_{n}^{( 2 d )} = \hbar \omega_{c} \left( n + \frac{1}{2} \right) , \qquad \text{(15.3)}
```

with the cyclotron frequency given by

<a id="eq-15.4"></a>

```math
\omega_{c} = \frac{eB}{mc} . \qquad \text{(15.4)}
```

<!-- pdf2md:indent -->
We then wanted to determine the degeneracy of these energy levels, called _Landau levels_. We defined the _guiding center coordinates_,

<a id="eq-15.5"></a>

```math
R_{x} : = x + \frac{c}{eB} \Pi_{y} , \quad R_{y} : = y - \frac{c}{eB} \Pi_{x} . \qquad \text{(15.5)}
```

These variables are conjugate, up to a multiplicative factor,

<a id="eq-15.6"></a>

```math
[ R_{x} ,R_{y} ] = - \frac{c}{eB} i \hbar = - i\ell_{B}^{2} , \qquad \text{(15.6)}
```

and both commute with the Hamiltonian. As we showed on the homework, this implies that the Hamiltonian is degenerate. Here, $`\ell_{B}`$ is the _magnetic length_, which is the length scale such that if we cut out a circular disk of radius $`\ell_{B}`$ orthogonal to the magnetic field, then the flux through the disk is on the order of one flux quantum:

<a id="eq-15.7"></a>

```math
\pi B\ell_{B}^{2} = \frac{hc}{2 e} \sim \frac{hc}{e} = \Phi_{0} , \qquad \text{(15.7)}
```

where $`\Phi_{0}`$ is the flux quantum.

<!-- pdf2md:indent -->
The guiding center coordinates are the coordinates of the center of the cyclotron orbit, which are a constant of the motion. This statement is equivalent to the statement that the guiding center coordinates commute with the Hamiltonian. In the quantum theory, the size of the orbit is set by the only length scale in the problem, the magnetic length. We expect that the degeneracy is the number of flux quanta passing through the sample, $`\sim \tfrac{BA}{\Phi}`$ , where $`A`$ is the area of the sample.

<!-- pdf2md:indent -->
Now we will calculate the degeneracy explicitly. We pick a particular gauge to work in, for convenience. We choose

<a id="eq-15.8"></a>

```math
A_{y} = Bx, \quad A_{x} = 0 . \qquad \text{(15.8)}
```

This is known as _Landau gauge_. In this gauge,

<a id="eq-15.9"></a>

```math
\begin{aligned} H_{2 d} &= \frac{p_{x}^{2}}{2 m} + \frac{\left( p_{y} - \tfrac{eBx}{c} \right)^{2}}{2 m} \\ &= \frac{p_{x}^{2}}{2 m} + \frac{1}{2} m\omega_{c}^{2} \left( x - \frac{cp_{y}}{eB} \right)^{2} . \end{aligned} \qquad \text{(15.9)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec15.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 74]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p75" href="pdf/MIT8_321F17_lec15.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 75]</sup></a> <sup>Lecture 15 8.321 Quantum Theory I, Fall 2017</sup>

In this gauge, $`[ p_{y} ,H ] = 0`$, so we can label states by their $`p_{y}`$ eigenvalue. For any fixed $`p_{y}`$, we get a one-dimensional simple harmonic oscillator of frequency $`\omega_{c}`$, which reproduces the spectrum

<a id="eq-15.10"></a>

```math
E_{n}^{( 2 d )} = \hbar \omega_{c} \left( n + \frac{1}{2} \right) . \qquad \text{(15.10)}
```

<!-- pdf2md:indent -->
The energy eigenfunctions take the form

<a id="eq-15.11"></a>

```math
\psi_{n,p_{y}} = e^{ip_{y} y/ \hbar} \phi_{n} \left( x - \frac{cp_{y}}{eB} \right) . \qquad \text{(15.11)}
```

This is a plane wave multiplied by a shifted SHO wavefunction. It is now clear that states with different values of $`p_{y}`$ will be degenerate. The degeneracy question then becomes the question of how many distinct values of $`p_{y}`$ exist for a system of a given area.

<!-- pdf2md:indent -->
Consider a sample of lengths $`L_{x}`$ and $`L_{y}`$ along the $`x`$- and $`y`$-directions, respectively, with periodic boundary conditions along the $`y`$-direction. We then must have

<a id="eq-15.12"></a>

```math
e^{ip_{y} L_{y} / \hbar} = 1 , \qquad \text{(15.12)}
```

which gives us quantized momentum modes along the $`y`$-direction,

<a id="eq-15.13"></a>

```math
p_{y} = \frac{2 \pi m \hbar}{L_{y}} ,m \in \mathbb{Z} . \qquad \text{(15.13)}
```

Each of the degenerate wavefunctions $`\psi_{n,p_{y}} ( x,y )`$ has a modulus $`\left| \phi_{n} \left( x - \tfrac{cp_{y}}{eB} \right) \right|`$ and is centered at

<a id="eq-15.14"></a>

```math
x = \left( \frac{c}{eB} \right) \left( \frac{2 \pi m \hbar}{L_{y}} \right) . \qquad \text{(15.14)}
```

However, we cannot arbitrarily shift these SHO groundstate wavefunctions, because the sample has a finite length $`L_{x}`$ in the $`x`$-direction. Thus, the $`y`$-direction momentum is quantized because of the finite length in the $`y`$-direction, and has a finite number of possible values because of the finite length in the $`x`$-direction. The number of independent states is then

<a id="eq-15.15"></a>

```math
g = \frac{L_{x}}{\left( \frac{c}{eB} \right) \left( \frac{2 \pi \hbar}{L_{y}} \right)} = \frac{eB L_{x} L_{y}}{2 \pi \hbar c} = \frac{eBA}{hc} = \frac{BA}{\Phi_{0}} , \qquad \text{(15.15)}
```

as we expected.

<!-- pdf2md:indent -->
In classical mechanics, we can prove that there is no diamagnetism. In classical statistical mechanics, everything is determined by the partition function,

<a id="eq-15.16"></a>

```math
Z \propto \int \prod \frac{\mathrm{d}x_i \,\mathrm{d}p_i}{(2\pi\hbar)^3} \; e^{-\beta \left(\sum_i \frac{\boldsymbol{p}_i^2}{2m} + V(\{\boldsymbol{x}_i\})\right)} \; . \qquad \text{(15.16)}
```

In the presence of a magnetic field, the Hamiltonian changes,

<a id="eq-15.17"></a>

```math
Z[\mathbf{A}] \propto \int \prod \frac{\mathrm{d}x_i \,\mathrm{d}p_i}{(2\pi\hbar)^3} \; e^{-\beta \left(\sum_i \frac{(\mathbf{p}_i - \frac{e}{c}\mathbf{A}(\mathbf{x}_i))^2}{2m} + V(\{\mathbf{x}_i\})\right)} \,. \qquad \text{(15.17)}
```

However, we can simply shift the momenta as $`\boldsymbol{p}_{i}^{\prime} = \boldsymbol{p}_{i} - \tfrac{e}{c} \boldsymbol{A} ( \boldsymbol{x}_{i} )`$, which then gives us $`Z [ A ] = Z [ A = 0 ]`$. Thus, classically, the magnetic field does not affect the statistical mechanics. However, we have just seen that in quantum mechanics, there is an effect. This effect is purely quantum mechanical.

<div align="right"><a href="pdf/MIT8_321F17_lec15.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 75]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p76" href="pdf/MIT8_321F17_lec15.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 76]</sup></a> <sup>Lecture 15 8.321 Quantum Theory I, Fall 2017</sup>

<!-- pdf2md:indent -->
We might wonder how a two-dimensional problem of motion in the $`x,y`$-plane turned into a one-dimensional SHO. The electron is localized around the guiding center coordinates. However, we see that the two coordinates do not commute with one another. Thus, there is only one real coordinate in the problem, and the other coordinate is its conjugate variable. This is why we are only solving a one-dimensional problem at the end of the day. Note that because $`R_{x}`$ and $`R_{y}`$ do not commute, we cannot be in a simultaneous eigenstate of both, so the location of guiding center itself must be smeared out.

<a id="02-15-2-composite-systems"></a>

## 15.2 Composite Systems

We now consider composite systems, which are systems composed of two (or more) subsystems. Suppose we have two systems $`A`$ and $`B`$, with Hilbert spaces $`\mathcal{H}_{A}`$ and $`\mathcal{H}_{B}`$, respectively. We want to obtain the Hilbert space of the composite space $`A + B`$, which is called the _tensor product_ of $`\mathcal{H}_{A}`$ and $`\mathcal{H}_{B}`$.

<!-- pdf2md:indent -->
Consider a basis $`|\{ \phi_{i} \} \rangle`$ of $`\mathcal{H}_{A}`$ and a basis $`|\{ \chi_{j} \} \rangle`$ of $`\mathcal{H}_{B}`$. We will define new vectors $`| \phi_{i} \rangle \otimes | \chi_{j} \rangle`$ that live in a new Hilbert space, denoted $`\mathcal{H}_{A + B} = \mathcal{H}_{A} \otimes \mathcal{H}_{B}`$. These $`| \phi_{i} \rangle \otimes | \chi_{j} \rangle`$ will provide a basis for the Hilbert space $`\mathcal{H}_{A + B}`$, meaning that any state in $`\mathcal{H}_{A + B}`$ can be decomposed as

<a id="eq-15.18"></a>

```math
| \psi_{A + B} \rangle = \sum_{i,j} \psi_{ij} | \phi_{i} \rangle \otimes | \chi_{j} \rangle . \qquad \text{(15.18)}
```

Often times, we will omit the tensor product symbol $`\otimes`$ for convenience, when the meaning is clear. Thus, we will write $`| \phi_{i} \rangle | \chi_{j} \rangle = | \phi_{i} \rangle \otimes | \chi_{j} \rangle`$.

<!-- pdf2md:indent -->
We can then write down operators on $`\mathcal{H}_{A + B}`$ and formulate the quantum theory as we have before. There are classes of operators that act on only one of the two subsystems, such as $`\mathcal{O} = \mathcal{O}_{A} \otimes \boldsymbol{𝟙}_{B}`$, but in general we can have operators that act nontrivially on both subsystems at once.

<!-- pdf2md:indent -->
Consider, in particular, a system of two spin- $`\frac{1}{2}`$ particles $`A`$ and $`B`$. Some possible states in the composite Hilbert space can be written as a single tensor product, such as

<a id="eq-15.19"></a>

```math
|\uparrow_{A} \rangle \otimes | \uparrow_{B} \rangle , \quad |\downarrow_{A} \rangle \otimes | \uparrow_{B} \rangle , \quad |\uparrow_{A} \rangle \otimes \left[ \frac{1}{\sqrt{2}} ( |\uparrow_{B} \rangle + |\downarrow_{B} \rangle ) \right] . \qquad \text{(15.19)}
```

There are clearly an infinite number of such states. There are also more interesting states (entangled states) that cannot be written as a single tensor product, such as

<a id="eq-15.20"></a>

```math
\frac{1}{\sqrt{2}} ( |\uparrow_{A} \rangle \otimes | \downarrow_{B} \rangle - | \downarrow_{A} \rangle \otimes | \uparrow_{B} \rangle ) . \qquad \text{(15.20)}
```

<!-- pdf2md:indent -->
Some of the operators on this Hilbert space act only on one of the subsystems, such as $`\sigma_{A}^{z} \otimes \boldsymbol{𝟙}_{B} : = \sigma_{A}^{z}`$ (the second way of writing this is a notational convenience). However, there are more general operators that act nontrivially on both subsystems simultaneously, such as $`\sigma_{A}^{x} \otimes \sigma_{B}^{y} : = \sigma_{A}^{x} \sigma_{B}^{y}`$.

**15.2.1 Quantum Entanglement**

Two subsystems $`A`$ and $`B`$ of a quantum mechanical system can be entangled with one another. For example, consider again the system of two spin-$`\frac{1}{2}`$ particles $`A`$ and $`B`$. Some states, such as

<a id="eq-15.21"></a>

```math
|\uparrow_{A} \rangle \otimes | \downarrow_{B} \rangle , \quad |\uparrow_{A} \rangle \otimes | \downarrow_{B} \rangle , \qquad \text{(15.21)}
```

have the property that if we restrict our view to only one of the subsystems, then the system is in a well-defined state of that subsystem. By contrast, if we consider a state such as

<a id="eq-15.22"></a>

```math
\frac{1}{\sqrt{2}} ( |\uparrow_{A} \rangle \otimes | \downarrow_{B} \rangle \pm | \downarrow_{A} \rangle \otimes | \uparrow_{B} \rangle ) , \qquad \text{(15.22)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec15.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 76]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p77" href="pdf/MIT8_321F17_lec15.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 77]</sup></a> <sup>Lecture 15 8.321 Quantum Theory I, Fall 2017</sup>

then we see that neither spin by itself is in a definite quantum state, despite the fact that the composite system is in a definite state. This is an _entangled state_.

<!-- pdf2md:indent -->
Entanglement is a statement about the relation of subsystems of a system to one another. It does not make sense to ask if the state of a system “is entangled.” Instead, we can make statements about whether two subsystems are entangled with one another. If we have subsystems $`A`$ and $`B`$ of some composite system, then an unentangled state is precisely one that can be factored as a tensor product of states of the two subsystems,

<a id="eq-15.23"></a>

```math
| \psi_{A + B} \rangle = | \psi_{A} \rangle \otimes | \psi_{B} \rangle . \qquad \text{(15.23)}
```

An entangled state is one that cannot be factorized in this way.


---

[← Lecture 14 Notes](15-lecture-14-notes.md) · [Contents](00-contents.md) · [Lecture 18 Notes →](17-lecture-18-notes.md)
