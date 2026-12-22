[← Lecture 25 Notes](24-lecture-25-notes.md) · [Contents](00-contents.md) · [Recitation 1 Notes →](26-recitation-1-notes.md)

---

# Lecture 26 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p110" href="pdf/MIT8_321F17_lec26.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 110]</sup></a> <sup>Lecture 26 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-26-dec-11-2017"></a>Lecture 26 (Dec. 11, 2017)

## <a id="s-26-1-harmonic-perturbations"></a>26.1 Harmonic Perturbations

We now study perturbations of the form

<a id="eq-26.1"></a>

```math
H_{1} ( t ) = Ve^{- i\omega t} + V^{\dagger} e^{i\omega t} . \qquad \text{(26.1)}
```

Here, $`V`$ is some operator acting on the Hilbert space that depends on the degrees of freedom in the system. We assume that $`V`$ is “weak,” so that we can hope to treat it perturbatively.

<!-- pdf2md:indent -->
If this perturbation acts for a long time, we expect that it will induce a transition from the initially prepared state $`| i \rangle`$ to some final state $`| f \rangle`$ where the system has absorbed energy $`\hbar \omega`$ from the perturbation, i.e.,

<a id="eq-26.2"></a>

```math
E_{f} - E_{i} = \hbar \omega . \qquad \text{(26.2)}
```

In the last class, we computed the transition amplitude for an arbitrary time-dependent perturbation at first order:

<a id="eq-26.3"></a>

```math
c_{fi} ( t ) = - \frac{i}{\hbar} \int_{0}^{t} d t^{\prime} \langle f | H_{1} | i \rangle e^{i\omega_{fi} t^{\prime}} . \qquad \text{(26.3)}
```

For the case of harmonic perturbations, we find

<a id="eq-26.4"></a>

```math
\begin{aligned} c_{fi} ( t ) &= - \frac{i}{\hbar} \int_{0}^{t} d t^{\prime} \left[ \langle f | V | i \rangle e^{i ( \omega_{fi} - \omega ) t^{\prime}} + \langle f | V^{\dagger} | i \rangle e^{i ( \omega_{fi} + \omega ) t^{\prime}} \right] \\ &= \frac{1}{\hbar} \left[ \langle f | V | i \rangle \left( \frac{1 - e^{i ( \omega_{fi} - \omega ) t}}{\omega_{fi} - \omega} \right) + \langle f | V^{\dagger} | i \rangle \left( \frac{1 - e^{i ( \omega_{fi} + \omega ) t}}{\omega_{fi} + \omega} \right) \right] . \end{aligned} \qquad \text{(26.4)}
```

As $`t \to \infty , | c_{fi} |^{2}`$ is appreciable if either $`\omega_{fi} - \omega \approx 0`$, i.e., $`E_{f} \approx E_{i} + \hbar \omega`$ (absorption), or if $`\omega_{fi} + \omega \approx 0`$, i.e., $`E_{f} = E_{i} - \hbar \omega`$ (emission).

<!-- pdf2md:indent -->
We now specialize to the case where $`\omega`$ is tuned so that

<a id="eq-26.5"></a>

```math
E_{f} - E_{i} \approx \hbar \omega . \qquad \text{(26.5)}
```

In this case, the second term in Eq. ([26.4](#eq-26.4)) is small compared to the first, so we can write

<a id="eq-26.6"></a>

```math
c_{fi} ( t ) \approx \frac{1}{\hbar} \langle f | V | i \rangle \left( \frac{1 - e^{i ( \omega_{fi} - \omega ) t}}{\omega_{fi} - \omega} \right) . \qquad \text{(26.6)}
```

The transition probability is then

<a id="eq-26.7"></a>

```math
\begin{aligned}
P_{fi}(t) &= |c_{fi}(t)|^{2} \\ 
&= \frac{1}{\hbar^{2}} |\langle f|V|i\rangle|^{2} \frac{\left|1 - e^{i(\omega_{fi} - \omega)t}\right|^{2}}{(\omega_{fi} - \omega)^{2}} \\ 
&= \frac{1}{\hbar^{2}} |\langle f|V|i\rangle|^{2} \frac{\sin^{2}\left(\frac{(\omega_{fi} - \omega)t}{2}\right)}{\left(\frac{(\omega_{fi} - \omega)t}{2}\right)^{2}} t^{2}.
\end{aligned} \qquad \text{(26.7)}
```

In this last line, we have simply used

<a id="eq-26.8"></a>

```math
\begin{aligned} \left| 1 - e^{i\theta} \right|^{2} &= \left| e^{i\theta / 2} \left( e^{- i\theta / 2} - e^{i\theta / 2} \right) \right|^{2} \\ &= \left| - 2 i \sin \frac{\theta}{2} \right|^{2} \\ &= 4 \sin^{2} \frac{\theta}{2} . \end{aligned} \qquad \text{(26.8)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec26.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 110]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p111" href="pdf/MIT8_321F17_lec26.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 111]</sup></a> <sup>Lecture 26 8.321 Quantum Theory I, Fall 2017</sup>

<!-- pdf2md:indent -->
Now, consider the function

<a id="eq-26.9"></a>

```math
f ( x,t ) = \frac{\sin^{2} tx}{tx^{2}} , \qquad \text{(26.9)}
```

which is shown below:

```math
f ( x , t )
```

t

x

At $`x = 0`$, we have $`f ( 0 ,t ) = t`$. As $`x \to \infty , f ( x,t ) \to 0`$. The function oscillates with a period proportional to $`1 /t`$. As $`t \to \infty`$, the function decays to zero very quickly, but $`f ( 0 ,t ) = t \to \infty`$. Thus, this appears to be approaching something like a delta function. We can check this by noting that

<a id="eq-26.10"></a>

```math
\begin{aligned} \int_{-\infty}^{\infty} d x \frac{\sin^{2} tx}{tx^{2}} &= \int_{-\infty}^{\infty} \frac{d ( tx )}{t} \frac{\sin^{2} tx}{tx^{2}} \\ &= \int_{-\infty}^{\infty} d u \frac{\sin^{2} u}{u^{2}} \\ &= \pi , \end{aligned} \qquad \text{(26.10)}
```

which we see is independent of $`t`$. We conclude that

<a id="eq-26.11"></a>

```math
\lim_{t \to \infty} \frac{\sin^{2} tx}{tx^{2}} = \pi \delta ( x ) . \qquad \text{(26.11)}
```

<!-- pdf2md:indent -->
Thus,

<a id="eq-26.12"></a>

```math
\lim_{t \to \infty} P_{fi} ( t ) = \frac{1}{\hbar^{2}} | \langle f | V | i \rangle |^{2} \pi \delta \left( \frac{\omega_{fi} - \omega}{2} \right) t = \frac{2 \pi}{\hbar^{2}} | \langle f | V | i \rangle |^{2} \delta ( \omega_{f i} - \omega ) t. \qquad \text{(26.12)}
```

This may seem odd, because the result we found is that as $`t \to \infty`$, the probability of transition diverges to infinity, because it is proportional to $`t`$. The interpretation here is that there is a constant transition rate,

<a id="eq-26.13"></a>

```math
R_{fi} = \frac{P_{fi}}{t} = \frac{2 \pi}{\hbar^{2}} | \langle f | V | i \rangle |^{2} \delta ( \omega_{fi} - \omega ) . \qquad \text{(26.13)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec26.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 111]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p112" href="pdf/MIT8_321F17_lec26.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 112]</sup></a> <sup>Lecture 26 8.321 Quantum Theory I, Fall 2017</sup>

<!-- pdf2md:indent -->
In general, there will be several possible final states $`| f \rangle`$ to which $`H_{1}`$ can induce a transition. The total transition rate is then given by the sum over all final states $`| f \rangle`$ of this rate. We define the density of states $`\rho ( E )`$ such that $`\rho ( E )`$ d$`E`$ is the number of states between $`E`$ and $`E`$ + d$`E`$. Then the net transition rate out of the initial state is given by

<a id="eq-26.14"></a>

```math
\begin{aligned} W_{i, \text{ out }} &= \sum_{f} R_{fi} \\ &= \int d E_{f} \rho ( E_{f} ) \frac{2 \pi}{\hbar^{2}} | \langle f | V | i \rangle |^{2} \delta ( \omega_{f} - \omega_{i} - \omega ) . \end{aligned} \qquad \text{(26.14)}
```

Changing variables in the delta function, we reach

<a id="eq-26.15"></a>

```math
W_{i, \text{ out }} = \int d E_{f} \rho ( E_{f} ) \frac{2 \pi}{\hbar} | \langle f | V | i \rangle |^{2} \delta ( E_{f} - E_{i} - \hbar \omega ) . \qquad \text{(26.15)}
```

This famous result is known as _Fermi’s Golden Rule_.

**26.1.1 The Photoelectric Effect**

Consider an electron in a hydrogen atom interacting with an external EM field. This system has Hamiltonian

<a id="eq-26.16"></a>

```math
H = \frac{\left( \boldsymbol{p} - \tfrac{e}{c} \boldsymbol{A} \right)^{2}}{2 m} - \frac{e^{2}}{r} , \qquad \text{(26.16)}
```

where $`\boldsymbol{A}`$ is the external vector potential. Take the vector potential to be of the form

<a id="eq-26.17"></a>

```math
\boldsymbol{A} = \boldsymbol{A}_{0} \cos ( \omega t - \boldsymbol{k} \cdot \boldsymbol{r} ) , \qquad \text{(26.17)}
```

and assume that $`\boldsymbol{A}_{0}`$ is weak. We can then write

<a id="eq-26.18"></a>

```math
H = \underbrace{\frac{\boldsymbol{p}^{2}}{2 m} - \frac{e^{2}}{r}}_{H_{0}} - \frac{e}{2 mc} ( \boldsymbol{p} \cdot \boldsymbol{A} + \boldsymbol{A} \cdot \boldsymbol{p} ) + \frac{e^{2}}{2 mc^{2}} \boldsymbol{A}^{2} . \qquad \text{(26.18)}
```

where $`H_{0}`$ is the hydrogen atom Hamiltonian. The final term, proportional to $`\boldsymbol{A}^{2}`$, does not contribute to the problem we are considering at first order in perturbation theory, so we will simply drop it here.

<!-- pdf2md:indent -->
It is convenient to work in Coulomb gauge, $`\nabla \cdot \boldsymbol{A} = 0`$. In this gauge,

<a id="eq-26.19"></a>

```math
( \boldsymbol{p} \cdot \boldsymbol{A} + \boldsymbol{A} \cdot \boldsymbol{p} ) \psi = ( - i \hbar \nabla \cdot \boldsymbol{A} + 2 \boldsymbol{A} \cdot \boldsymbol{p} ) = 2 \boldsymbol{A} \cdot \boldsymbol{p} \psi . \qquad \text{(26.19)}
```

Thus, we can use

<a id="eq-26.20"></a>

```math
H = H_{0} + H_{1} \qquad \text{(26.20)}
```

with

<a id="eq-26.21"></a>

```math
\begin{aligned} H_{1} &= - \frac{e}{mc} \cos ( \omega t - \boldsymbol{k} \cdot \boldsymbol{r} ) \boldsymbol{A}_{0} \cdot \boldsymbol{p} \\ &= - \frac{e}{2 mc} \left( e^{i ( \omega t - \boldsymbol{k} \cdot \boldsymbol{r} )} + e^{- i ( \omega t - \boldsymbol{k} \cdot \boldsymbol{r} )} \right) \boldsymbol{A}_{0} \cdot \boldsymbol{p} . \end{aligned} \qquad \text{(26.21)}
```

The first term gives the transition rate proportional to $`\delta ( E_{f} - E_{i} + \hbar \omega )`$, while the second term gives the transition rate proportional to $`\delta ( E_{f} - E_{i} - \hbar \omega )`$.

<div align="right"><a href="pdf/MIT8_321F17_lec26.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 112]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p113" href="pdf/MIT8_321F17_lec26.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 113]</sup></a> <sup>Lecture 26 8.321 Quantum Theory I, Fall 2017</sup>

<!-- pdf2md:indent -->
If we take the atom to initially be in its ground state, then only the second term can contribute, so Fermi’s Golden Rule gives

<a id="eq-26.22"></a>

```math
R_{0 \to f} = \frac{2 \pi}{\hbar} \sum_{\boldsymbol{k}_{f}} \left| \langle \boldsymbol{k}_{f} | \frac{e}{2 mc} \boldsymbol{A}_{0} \cdot \boldsymbol{p} e^{- i \boldsymbol{k} \cdot \boldsymbol{r}} | 0 \rangle \right|^{2} \delta ( E_{f} - E_{0} - \hbar \omega ) . \qquad \text{(26.22)}
```

Here, $`| 0 \rangle`$ denotes the ground state of the hydrogen atom, with wavefunction

<a id="eq-26.23"></a>

```math
\psi_0(\mathbf{x}) = \langle \mathbf{x} | 0 \rangle = \frac{1}{(\pi a_0^3)^{1/2}} e^{-r/a_0}, \qquad \text{(26.23)}
```

where $`a_{0}`$ is the Bohr radius. The ket $`| \boldsymbol{k}_{f} \rangle`$ is a plane wave state with wave vector $`\boldsymbol{k}_{f}`$, which describes the electron that is kicked out of the atom by the perturbation.

<!-- pdf2md:indent -->
We can compute the matrix element in the transition rate by putting the system in a box of side length $`L`$, which gives

<a id="eq-26.24"></a>

```math
\begin{aligned}
\frac{e}{2mc}\mathbf{A}_{0} \cdot \int d^{3}x \, \frac{e^{-i\mathbf{k}_{f} \cdot \mathbf{r}}}{L^{3/2}} (-i\hbar\nabla) \frac{e^{-r/a_{0}}}{\left(\pi a_{0}^{3}\right)^{1/2}} &= \frac{e}{2mc}\mathbf{A}_{0} \cdot \int \frac{d^{3}x}{L^{3/2}} \left(i\hbar\nabla\left(e^{-i\mathbf{k}_{f} \cdot \mathbf{r}}\right)\right) \frac{e^{-r/a_{0}}}{\left(\pi a_{0}^{3}\right)^{1/2}} \\ 
&= \frac{e\hbar}{2mc} \frac{\mathbf{A}_{0} \cdot \mathbf{k}_{f}}{L^{3/2} \left(\pi a_{0}^{3}\right)^{1/2}} \int d^{3}x \ e^{-i\mathbf{k}_{f} \cdot \mathbf{r}} e^{-r/a_{0}} \\ 
&= \frac{e\hbar}{2mc} \frac{\mathbf{A}_{0} \cdot \mathbf{k}_{f}}{L^{3/2} \left(\pi a_{0}^{3}\right)^{1/2}} \frac{8\pi}{a_{0} \left(k_{f}^{2} + 1/a_{0}^{2}\right)^{2}}.
\end{aligned} \qquad \text{(26.24)}
```

Note that we have ignored the factor of $`e^{i \boldsymbol{k} \cdot \boldsymbol{r}}`$ in this matrix element; this was not an accident. For typical wavelengths involved in photo-ionization, $`| \boldsymbol{k} || \boldsymbol{k}_{f} |`$.

<!-- pdf2md:indent -->
For the sum over final states, we make the replacement

<a id="eq-26.25"></a>

```math
\sum_{\boldsymbol{k}_{f}} \to L^{3} \int \frac{d^{3} k_{f}}{( 2 \pi )^{3}} . \qquad \text{(26.25)}
```

The logic is that, in a box of size $`L`$, the set of allowed momenta has spacing 2$`\pi /L`$, and so each differential element in the integral is of the form

<a id="eq-26.26"></a>

```math
\frac{d k_{x}}{( 2 \pi /L )} , \qquad \text{(26.26)}
```

which gives the form of the replacement above.

<!-- pdf2md:indent -->
Putting everything together, we then have

<a id="eq-26.27"></a>

<!-- pdf2md:fix \begin{aligned} R_{0 \to f} &= \frac{2 \pi}{\hbar} \frac{L^{3}}{L^{3}} \int \frac{d^{3} k_{f}}{( 2 \pi )^{3}} \left( \frac{e \hbar}{2 mc} \right)^{2} \frac{( \boldsymbol{A}_{0} \cdot \boldsymbol{k}_{f} )^{2}}{\pi a_{0}^{3}} \frac{( 8 \pi )^{2}}{a_{0}^{2} \left( k_{f}^{2} + 1 /a_{0}^{2} \right)^{4}} \delta ( E_{f} - E_{0} - \hbar \omega ) \\ &= \frac{e^{2} \hbar}{2 m^{2} c^{2} a_{0}^{5}} \int \frac{d k_{f} k_{f}^{2} \text{ dΩ }}{( 2 \pi )^{3}} \frac{( \boldsymbol{A}_{0} \cdot \boldsymbol{k}_{f} )^{2} ( 8 \pi )^{2}}{\left( k_{f}^{2} + 1 /a_{0}^{2} \right)^{4}} \delta \left( \frac{\hbar^{2} k_{f}^{2}}{2 m} - E_{0} - \hbar \omega \right) \\ &= \frac{e^{2} k_{f}}{2 mc^{2} a_{0}^{5} \hbar} \int \frac{\text{ dΩ }}{( 2 \pi )^{3}} \frac{( \boldsymbol{A}_{0} \cdot \boldsymbol{k}_{f} )^{2} ( 8 \pi )^{2}}{\left( k_{f}^{2} + 1 /a_{0}^{2} \right)^{4}} , \end{aligned} \qquad \text{(26.27)} -->

```math
\begin{aligned} R_{0 \to f} &= \frac{2 \pi}{\hbar} \frac{L^{3}}{L^{3}} \int \frac{d^{3} k_{f}}{( 2 \pi )^{3}} \left( \frac{e \hbar}{2 mc} \right)^{2} \frac{( \boldsymbol{A}_{0} \cdot \boldsymbol{k}_{f} )^{2}}{\pi a_{0}^{3}} \frac{( 8 \pi )^{2}}{a_{0}^{2} \left( k_{f}^{2} + 1 /a_{0}^{2} \right)^{4}} \delta ( E_{f} - E_{0} - \hbar \omega ) \\ &= \frac{e^{2} \hbar}{2 m^{2} c^{2} a_{0}^{5}} \int \frac{d k_{f} k_{f}^{2} \text{ dΩ }}{( 2 \pi )^{3}} \frac{( \boldsymbol{A}_{0} \cdot \boldsymbol{k}_{f} )^{2} ( 8 \pi )^{2}}{\left( k_{f}^{2} + 1 /a_{0}^{2} \right)^{4}} \delta \left( \frac{\hbar^{2} k_{f}^{2}}{2 m} - E_{0} - \hbar \omega \right) \\ &= \frac{e^{2} k_{f}}{2 mc^{2} a_{0}^{5} \hbar} \int \frac{\text{ dΩ }}{( 2 \pi )^{3}} \frac{( \boldsymbol{A}_{0} \cdot \boldsymbol{k}_{f} )^{2} ( 8 \pi )^{2}}{\left( k_{f}^{2} + 1 /a_{0}^{2} \right)^{4}} , \end{aligned} \qquad \text{(26.27)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec26.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 113]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p114" href="pdf/MIT8_321F17_lec26.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 114]</sup></a> <sup>Lecture 26 8.321 Quantum Theory I, Fall 2017</sup>

with $`k_{f}`$ determined by energy conservation. The only angular dependence is in $`\boldsymbol{A}_{0} \cdot \boldsymbol{k}_{f}`$, so using

<a id="eq-26.28"></a>

```math
\int \text{ dΩ } \cos^{2} \theta = \frac{4 \pi}{3} \qquad \text{(26.28)}
```

we reach the final result,

<a id="eq-26.29"></a>

```math
R_{0 \to f} = \frac{1 6 e^{2} k_{f}^{3} A_{0}^{2}}{3 mc^{2} \hbar a_{0}^{5}} \frac{1}{\left( k_{f}^{2} + 1 /a_{0}^{2} \right)^{4}} . \qquad \text{(26.29)}
```


---

[← Lecture 25 Notes](24-lecture-25-notes.md) · [Contents](00-contents.md) · [Recitation 1 Notes →](26-recitation-1-notes.md)
